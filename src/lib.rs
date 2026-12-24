//! Deterministic, hardware-independent admission policy. Callers supply monotonic
//! seconds and a *new* sample each tick. A separate watchdog is needed in production.
use std::process::Child;

/// Temperatures and per-sensor limits in whole degrees Celsius, ordered
/// edge, junction, memory. These example margins are for simulation only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    pub current: [i16; 3],
    pub critical: [i16; 3],
}

pub const IDLE_SECONDS: u64 = 45;
pub const COOL_SECONDS: u64 = 10;
const MAX_GAP: u64 = 2;
const STOP_MARGIN: i16 = 15;
const WARNING_MARGIN: i16 = 20;
const RECOVERY_MARGIN: i16 = 25;
const RISE_PER_SECOND: i16 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Missing,
    Invalid,
    ChangedLimits,
    Stale,
    Hot,
    RapidRise,
    Suspend,
    Watchdog,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Disarmed,
    Ready,
    Warning,
    Locked(Fault),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotReady,
    Busy,
    NeedsAcknowledgement,
    Cooling,
    NoTrip,
}

/// Dropping an owned worker must cancel and reap its work. An implementation
/// wrapping a process tree must contain its descendants as well.
pub trait Worker {
    /// Return true when a direct child exited on its own.
    fn finished(&mut self) -> std::io::Result<bool> {
        Ok(false)
    }
    /// A policy tick, never a user activity event, may renew this deadline.
    fn heartbeat(&mut self) -> bool {
        true
    }
    /// Preserve timeout state even if a caller requests an unload before the next tick.
    fn expired(&self) -> bool {
        false
    }
    fn cancel(&mut self) -> std::io::Result<()>;
}

/// Owns a single child without descendants. Only used for the offline test helper.
pub struct ChildWorker(Child);
impl ChildWorker {
    pub fn new(child: Child) -> Self {
        Self(child)
    }
    pub fn id(&self) -> u32 {
        self.0.id()
    }
}
impl Worker for ChildWorker {
    fn cancel(&mut self) -> std::io::Result<()> {
        if self.0.try_wait()?.is_none() {
            if let Err(error) = self.0.kill() {
                if self.0.try_wait()?.is_none() {
                    return Err(error);
                }
            }
            self.0.wait()?;
        }
        Ok(())
    }
}
impl Drop for ChildWorker {
    fn drop(&mut self) {
        let _ = self.cancel();
    }
}

struct Slot<W> {
    worker: W,
    last_activity: u64,
}

/// The constructor takes no device handles and never starts a worker.
/// A failed cancellation retains the slot so a second worker cannot start.
pub struct Supervisor<W: Worker> {
    last: Option<(u64, Sample)>,
    clock: Option<u64>,
    sampled_at: Option<std::time::Instant>,
    cool_since: Option<u64>,
    mode: Mode,
    slot: Option<Slot<W>>,
}

impl<W: Worker> Default for Supervisor<W> {
    fn default() -> Self {
        Self {
            last: None,
            clock: None,
            sampled_at: None,
            cool_since: None,
            mode: Mode::Disarmed,
            slot: None,
        }
    }
}

impl<W: Worker> Supervisor<W> {
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn occupied(&self) -> bool {
        self.slot.is_some()
    }

    pub fn unload(&mut self) -> std::io::Result<()> {
        if let Some(slot) = &mut self.slot {
            if let Err(e) = slot.worker.cancel() {
                self.mode = Mode::Locked(Fault::Manual);
                self.cool_since = None;
                return Err(e);
            }
            if slot.worker.expired() && !matches!(self.mode, Mode::Locked(_)) {
                self.mode = Mode::Locked(Fault::Watchdog);
                self.cool_since = None;
            }
            self.slot = None;
        }
        Ok(())
    }

    fn trip(&mut self, reason: Fault) -> std::io::Result<()> {
        if !matches!(self.mode, Mode::Locked(_)) {
            self.mode = Mode::Locked(reason);
        }
        self.cool_since = None;
        self.last = None;
        self.sampled_at = None;
        self.unload()
    }
    pub fn suspend(&mut self) -> std::io::Result<()> {
        self.trip(Fault::Suspend)
    }
    pub fn stop(&mut self) -> std::io::Result<()> {
        self.trip(Fault::Manual)
    }

    /// Call even if telemetry has failed. A duplicated or regressing timestamp
    /// cannot extend a lease or qualify as another second of cooling.
    pub fn tick(&mut self, now: u64, input: Option<Sample>) -> std::io::Result<()> {
        if let Some(clock) = self.clock {
            if now <= clock {
                return self.trip(Fault::Stale);
            }
            if now - clock > MAX_GAP {
                self.clock = Some(now);
                return self.trip(Fault::Stale);
            }
        }
        self.clock = Some(now);
        let Some(sample) = input else {
            return self.trip(Fault::Missing);
        };
        let mut margin = i16::MAX;
        for (temp, limit) in sample.current.into_iter().zip(sample.critical) {
            if !(-20..=160).contains(&temp) || !(50..=130).contains(&limit) {
                return self.trip(Fault::Invalid);
            }
            margin = margin.min(limit - temp);
        }
        if margin <= STOP_MARGIN {
            return self.trip(Fault::Hot);
        }
        if let Some((then, old)) = self.last {
            if old.critical != sample.critical {
                return self.trip(Fault::ChangedLimits);
            }
            let delta = RISE_PER_SECOND * (now - then) as i16;
            if sample
                .current
                .iter()
                .zip(old.current)
                .any(|(a, b)| a - b >= delta)
            {
                return self.trip(Fault::RapidRise);
            }
        }
        self.last = Some((now, sample));
        self.sampled_at = Some(std::time::Instant::now());
        if margin >= RECOVERY_MARGIN {
            self.cool_since.get_or_insert(now);
        } else {
            self.cool_since = None;
        }
        if matches!(self.mode, Mode::Locked(_)) {
            return self.unload();
        }
        if margin <= WARNING_MARGIN {
            self.mode = Mode::Warning;
            return self.unload();
        }
        if self.mode == Mode::Warning && self.cooled() {
            self.mode = Mode::Disarmed;
        }
        if let Some(slot) = &mut self.slot {
            if slot.worker.expired() {
                return self.trip(Fault::Watchdog);
            }
            match slot.worker.finished() {
                Ok(true) => return self.unload(),
                Err(err) => {
                    self.trip(Fault::Watchdog)?;
                    return Err(err);
                }
                Ok(false) => {}
            }
            if now - slot.last_activity >= IDLE_SECONDS {
                return self.unload();
            }
            if !slot.worker.heartbeat() {
                return self.trip(Fault::Watchdog);
            }
        }
        Ok(())
    }

    fn cooled(&self) -> bool {
        matches!((self.clock,self.cool_since),(Some(now),Some(start)) if now-start>=COOL_SECONDS)
    }
    /// Acknowledging never reopens the previous worker or enables admission.
    pub fn acknowledge(&mut self) -> Result<(), Refusal> {
        if !matches!(self.mode, Mode::Locked(_)) {
            return Err(Refusal::NoTrip);
        }
        if self.occupied() {
            return Err(Refusal::Busy);
        }
        if !self.cooled() {
            return Err(Refusal::Cooling);
        }
        self.mode = Mode::Disarmed;
        Ok(())
    }
    pub fn arm(&mut self) -> Result<(), Refusal> {
        if matches!(self.mode, Mode::Locked(_)) {
            return Err(Refusal::NeedsAcknowledgement);
        }
        if !self.cooled() {
            return Err(Refusal::Cooling);
        }
        self.mode = Mode::Ready;
        Ok(())
    }

    /// Invoke the constructor only after admission, on the same tick as the
    /// latest sample. Passing an outdated timestamp cannot refresh an idle job.
    pub fn start(&mut self, now: u64, create: impl FnOnce() -> W) -> Result<(), Refusal> {
        if self.mode != Mode::Ready || self.clock != Some(now) {
            return Err(Refusal::NotReady);
        }
        if self.occupied() {
            return Err(Refusal::Busy);
        }
        self.slot = Some(Slot {
            worker: create(),
            last_activity: now,
        });
        Ok(())
    }
    pub fn activity(&mut self, now: u64) -> Result<(), Refusal> {
        if self.mode != Mode::Ready || self.clock != Some(now) {
            return Err(Refusal::NotReady);
        }
        let slot = self.slot.as_mut().ok_or(Refusal::NotReady)?;
        if slot.worker.expired() {
            return Err(Refusal::NotReady);
        }
        slot.last_activity = now;
        Ok(())
    }
}
impl<W: Worker> Drop for Supervisor<W> {
    fn drop(&mut self) {
        let _ = self.unload();
    }
}

pub mod map;

pub mod catalogue;
pub mod live;
pub mod video;

#[cfg(target_os = "linux")]
pub mod telemetry;

pub mod wall;

#[cfg(target_os = "linux")]
pub mod guard;
pub mod health;
pub mod providers;
pub mod service;

pub mod pictures;

pub mod places;

pub mod media;

#[cfg(feature = "native")]
pub mod camera_sources;
#[cfg(feature = "native")]
pub mod frames;
