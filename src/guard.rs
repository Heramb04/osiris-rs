//! CPU-only direct-child admission. No shell, model discovery, or GPU launch path.
use crate::{ChildWorker, Mode, Refusal, Slot, Supervisor, Worker};
use std::{
    fs, io,
    process::Child,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const HEARTBEAT_LIMIT: Duration = Duration::from_secs(3);
const MAX_PROBE_TIME: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy)]
pub struct Budget {
    /// Upper estimate of the worker's memory requirement, in KiB.
    pub worker_kib: u64,
    /// Memory kept free for the rest of the system, in KiB.
    pub reserve_kib: u64,
}

#[derive(Debug)]
pub enum Denied {
    Policy(Refusal),
    InvalidBudget,
    NoReading,
    InsufficientMemory,
    Spawn(io::Error),
}

fn available(raw: &str) -> Option<u64> {
    let mut matches = raw.lines().filter_map(|l| l.strip_prefix("MemAvailable:"));
    let mut fields = matches.next()?.split_whitespace();
    let value = fields.next()?.parse().ok()?;
    (fields.next() == Some("kB") && fields.next().is_none() && matches.next().is_none())
        .then_some(value)
}

impl Budget {
    fn check(self, free: Option<u64>) -> Result<(), Denied> {
        if self.worker_kib == 0 || self.reserve_kib == 0 {
            return Err(Denied::InvalidBudget);
        }
        let required = self
            .worker_kib
            .checked_add(self.reserve_kib)
            .ok_or(Denied::InvalidBudget)?;
        if free.ok_or(Denied::NoReading)? < required {
            return Err(Denied::InsufficientMemory);
        }
        Ok(())
    }
}

enum State {
    Running(Instant),
    Expired,
    Stop,
}
struct Signal {
    state: Mutex<State>,
    wake: Condvar,
    limit: Duration,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Signal {
    /// Only the watchdog waits here. The calling thread may stall indefinitely.
    fn wait(&self) {
        let mut state = lock(&self.state);
        while let State::Running(deadline) = *state {
            let now = Instant::now();
            if now >= deadline {
                *state = State::Expired;
                break;
            }
            state = self
                .wake
                .wait_timeout(state, deadline - now)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    fn send(&self, stop: bool) -> bool {
        let mut state = lock(&self.state);
        let State::Running(deadline) = *state else {
            return false;
        };
        let now = Instant::now();
        *state = if now >= deadline {
            State::Expired
        } else if stop {
            State::Stop
        } else {
            State::Running(now + self.limit)
        };
        self.wake.notify_one();
        matches!(*state, State::Running(_))
    }
}

/// No public constructor. Admission precedes child creation. A watchdog thread
/// keeps its own handle so stalled telemetry cannot prevent cancellation.
pub struct GuardedChild {
    child: Arc<Mutex<ChildWorker>>,
    signal: Arc<Signal>,
    thread: Option<JoinHandle<()>>,
}
impl GuardedChild {
    fn watch(child: Child, limit: Duration) -> io::Result<Self> {
        let owned = Arc::new(Mutex::new(ChildWorker::new(child)));
        let signal = Arc::new(Signal {
            state: Mutex::new(State::Running(Instant::now() + limit)),
            wake: Condvar::new(),
            limit,
        });
        let worker = Arc::clone(&owned);
        let receiver = Arc::clone(&signal);
        let thread = thread::Builder::new()
            .name("osiris-watchdog".into())
            .spawn(move || {
                receiver.wait();
                // cancel() rechecks the child after joining and retries failures.
                let _ = lock(&worker).cancel();
            })?;
        Ok(Self {
            child: owned,
            signal,
            thread: Some(thread),
        })
    }
}
impl Worker for GuardedChild {
    fn finished(&mut self) -> io::Result<bool> {
        Ok(lock(&self.child).0.try_wait()?.is_some())
    }
    fn heartbeat(&mut self) -> bool {
        if self.thread.as_ref().is_none_or(|t| t.is_finished()) {
            return false;
        }
        self.signal.send(false)
    }
    fn expired(&self) -> bool {
        match *lock(&self.signal.state) {
            State::Expired => true,
            State::Running(deadline) => Instant::now() >= deadline,
            State::Stop => false,
        }
    }
    fn cancel(&mut self) -> io::Result<()> {
        self.signal.send(true);
        let panicked = self.thread.take().is_some_and(|t| t.join().is_err());
        lock(&self.child).cancel()?;
        if panicked {
            return Err(io::Error::other("watchdog stopped unexpectedly"));
        }
        Ok(())
    }
}
impl Drop for GuardedChild {
    fn drop(&mut self) {
        let _ = self.cancel();
    }
}

impl Supervisor<GuardedChild> {
    /// The trusted application supplies a fixed, foreground, direct child. The
    /// memory snapshot is a preflight check, never a reservation or a hard limit.
    pub fn start_guarded(
        &mut self,
        now: u64,
        budget: Budget,
        spawn: impl FnOnce() -> io::Result<Child>,
    ) -> Result<(), Denied> {
        self.admit(
            now,
            budget,
            || available(&fs::read_to_string("/proc/meminfo").ok()?),
            spawn,
            HEARTBEAT_LIMIT,
        )
    }
    fn admit(
        &mut self,
        now: u64,
        budget: Budget,
        probe: impl FnOnce() -> Option<u64>,
        spawn: impl FnOnce() -> io::Result<Child>,
        limit: Duration,
    ) -> Result<(), Denied> {
        if self.mode != Mode::Ready || self.clock != Some(now) {
            return Err(Denied::Policy(Refusal::NotReady));
        }
        if self.occupied() {
            return Err(Denied::Policy(Refusal::Busy));
        }
        let started = Instant::now();
        budget.check(probe())?;
        if self
            .sampled_at
            .is_none_or(|sample| sample.elapsed() >= MAX_PROBE_TIME)
        {
            return Err(Denied::Policy(Refusal::NotReady));
        }
        if started.elapsed() >= MAX_PROBE_TIME {
            return Err(Denied::NoReading);
        }
        let worker =
            GuardedChild::watch(spawn().map_err(Denied::Spawn)?, limit).map_err(Denied::Spawn)?;
        self.slot = Some(Slot {
            worker,
            last_activity: now,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fault, Sample};
    use std::{path::Path, process::Command};
    const COOL: Sample = Sample {
        current: [45, 48, 55],
        critical: [100, 100, 105],
    };
    const PLAN: Budget = Budget {
        worker_kib: 100,
        reserve_kib: 200,
    };
    fn ready() -> Supervisor<GuardedChild> {
        let mut policy = Supervisor::default();
        for now in 0..=10 {
            policy.tick(now, Some(COOL)).unwrap();
        }
        policy.arm().unwrap();
        policy
    }
    fn start(limit: Duration) -> (Supervisor<GuardedChild>, u32) {
        let mut policy = ready();
        let mut id = 0;
        policy
            .admit(
                10,
                PLAN,
                || Some(300),
                || {
                    let child = Command::new("sleep").arg("15").spawn()?;
                    id = child.id();
                    Ok(child)
                },
                limit,
            )
            .unwrap();
        (policy, id)
    }
    fn exists(id: u32) -> bool {
        Path::new(&format!("/proc/{id}")).exists()
    }
    #[test]
    fn memory_parser_checks_units_presence_and_uniqueness() {
        assert_eq!(
            available("MemFree: 50 kB\nMemAvailable:  350 kB\n"),
            Some(350)
        );
        for text in [
            "",
            "MemAvailable: 5 MB",
            "MemAvailable: -1 kB",
            "MemAvailable: 500 kB abc",
            "MemAvailable: 1 kB\nMemAvailable: 2 kB",
        ] {
            assert!(available(text).is_none());
        }
    }
    #[test]
    fn no_spawn_on_missing_memory_overflow_or_insufficient_headroom() {
        for (plan, free) in [
            (PLAN, None),
            (PLAN, Some(299)),
            (
                Budget {
                    worker_kib: u64::MAX,
                    ..PLAN
                },
                Some(u64::MAX),
            ),
            (
                Budget {
                    reserve_kib: 0,
                    ..PLAN
                },
                Some(300),
            ),
        ] {
            let mut s = ready();
            assert!(
                s.admit(
                    10,
                    plan,
                    || free,
                    || panic!("unexpected spawn"),
                    HEARTBEAT_LIMIT
                )
                .is_err()
            );
            assert!(!s.occupied());
        }
    }
    #[test]
    fn stale_or_busy_requests_do_not_even_probe_memory() {
        let (mut s, _) = start(HEARTBEAT_LIMIT);
        for now in [10, 11] {
            assert!(
                s.admit(
                    now,
                    PLAN,
                    || panic!("unexpected probe"),
                    || panic!("unexpected spawn"),
                    HEARTBEAT_LIMIT
                )
                .is_err()
            );
        }
    }
    #[test]
    fn failed_launch_does_not_claim_the_slot() {
        let mut s = ready();
        assert!(matches!(
            s.admit(
                10,
                PLAN,
                || Some(300),
                || Err(io::Error::other("test")),
                HEARTBEAT_LIMIT
            ),
            Err(Denied::Spawn(_))
        ));
        assert!(!s.occupied());
    }
    #[test]
    fn independent_timeout_reaps_child_during_control_stall() {
        let (mut s, id) = start(Duration::from_millis(80));
        let limit = Instant::now() + Duration::from_secs(3);
        while exists(id) && Instant::now() < limit {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(
            !exists(id),
            "watchdog failed to reap its child during stall"
        );
        assert_eq!(s.activity(10), Err(Refusal::NotReady));
        s.tick(11, Some(COOL)).unwrap();
        assert_eq!(s.mode(), Mode::Locked(Fault::Watchdog));
        assert!(!s.occupied());
    }
    #[test]
    fn expired_job_cannot_restart_via_unload() {
        let (mut s, id) = start(Duration::from_millis(20));
        thread::sleep(Duration::from_millis(40));
        s.unload().unwrap();
        assert!(!exists(id));
        assert_eq!(s.mode(), Mode::Locked(Fault::Watchdog));
        assert!(
            s.start_guarded(10, PLAN, || panic!("unexpected restart"))
                .is_err()
        );
    }
    #[test]
    fn stale_real_clock_blocks_use_of_an_old_tick() {
        let mut s = ready();
        s.sampled_at = Instant::now().checked_sub(Duration::from_secs(2));
        assert!(matches!(
            s.admit(10, PLAN, || Some(300), || panic!("stale"), HEARTBEAT_LIMIT),
            Err(Denied::Policy(Refusal::NotReady))
        ));
    }
    #[test]
    fn reaps_a_completed_direct_child_on_the_next_tick() {
        let mut s = ready();
        s.start_guarded(10, PLAN, || Command::new("true").spawn())
            .unwrap();
        let end = Instant::now() + Duration::from_secs(2);
        for t in 11..=40 {
            thread::sleep(Duration::from_millis(10));
            s.tick(t, Some(COOL)).unwrap();
            if !s.occupied() || Instant::now() >= end {
                break;
            }
        }
        assert!(!s.occupied());
        assert_eq!(s.mode(), Mode::Ready);
    }
    #[test]
    fn normal_shutdown_and_drop_reap_immediately() {
        let (mut s, id) = start(HEARTBEAT_LIMIT);
        s.tick(11, Some(COOL)).unwrap();
        assert!(exists(id));
        s.stop().unwrap();
        assert!(!exists(id));
        let (owner, id) = start(HEARTBEAT_LIMIT);
        drop(owner);
        assert!(!exists(id));
    }
    #[test]
    fn heartbeat_does_not_reset_the_activity_timer() {
        let (mut s, id) = start(HEARTBEAT_LIMIT);
        for now in 11..=55 {
            s.tick(now, Some(COOL)).unwrap();
        }
        assert!(!s.occupied());
        assert!(!exists(id));
        assert_eq!(s.mode(), Mode::Ready);
    }
}
