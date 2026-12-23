//! Continuous analysis only observes the player clock. No code here can suspend
//! playback or hand a cached photograph back to the renderer.
use crate::video::{Detection, Source, Tally, Tracker, Update};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

static SESSION: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// Monotonic elapsed time since opening the view.
    pub now_ms: u64,
    /// Timestamp on the player's own timeline.
    pub media_ms: u64,
    /// Change this id whenever the player or its source is replaced.
    pub stream: u64,
    pub visible: bool,
    pub playing: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    session: u64,
    sequence: u64,
    stream: u64,
    media_ms: u64,
    started: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Waiting,
    Running,
    Stalled,
    DetectorTimeout,
    Stopped,
}
#[derive(Debug)]
pub struct Overlay {
    pub media_ms: u64,
    pub detections: Vec<Detection>,
    pub update: Update,
    pub total: Tally,
    pub recent_vehicles: u64,
}

#[derive(Default)]
struct TrafficWindow(VecDeque<(u64, u64)>);
impl TrafficWindow {
    fn add(&mut self, ms: u64, total: u64) -> u64 {
        let sec = ms / 1000;
        if self.0.back().is_none_or(|p| p.0 < sec) {
            self.0.push_back((sec, total))
        }
        while self
            .0
            .get(1)
            .is_some_and(|p| p.0.saturating_add(300) <= sec)
        {
            self.0.pop_front();
        }
        total - self.0[0].1
    }
}

pub struct Live {
    session: u64,
    sequence: u64,
    rate: u8,
    status: Status,
    stream: Option<u64>,
    previous: Option<u64>,
    last_advance: Option<u64>,
    next: u64,
    pending: Option<Ticket>,
    overlay: Option<Overlay>,
    tracker: Tracker,
    recent: TrafficWindow,
}

impl Live {
    pub fn start(source: Source, personal: bool, rate: u8) -> Option<Self> {
        if source != Source::Video || personal || !matches!(rate, 1 | 2 | 4 | 6) {
            return None;
        }
        let mut recent = TrafficWindow::default();
        recent.add(0, 0);
        Some(Self {
            session: SESSION.fetch_add(1, Ordering::Relaxed),
            sequence: 0,
            rate,
            status: Status::Waiting,
            stream: None,
            previous: None,
            last_advance: None,
            next: 0,
            pending: None,
            overlay: None,
            tracker: Tracker::default(),
            recent,
        })
    }
    pub fn set_rate(&mut self, rate: u8) -> bool {
        if !matches!(rate, 1 | 2 | 4 | 6) {
            return false;
        }
        self.rate = rate;
        true
    }
    pub fn status(&self) -> &Status {
        &self.status
    }
    pub fn overlay(&self) -> Option<&Overlay> {
        self.overlay.as_ref()
    }
    pub fn stop(&mut self) {
        self.pending = None;
        self.overlay = None;
        self.status = Status::Stopped;
    }
    fn clear(&mut self) {
        self.overlay = None;
        self.status = Status::Waiting;
        // Invalidate in-flight work without granting a second slot before it returns.
        self.sequence = self.sequence.wrapping_add(1);
    }
    /// Call on every display tick, including buffering and visibility changes.
    /// A ticket allows one asynchronous read. No queued frame is retained.
    pub fn tick(&mut self, f: Frame) -> Option<Ticket> {
        if matches!(
            self.status,
            Status::Stopped | Status::Stalled | Status::DetectorTimeout
        ) {
            return None;
        }
        // Surface a wedged inference job separately from a frozen player.
        // Require an explicit restart instead of stacking more work.
        if self
            .pending
            .is_some_and(|job| f.now_ms.saturating_sub(job.started) > 18_000)
        {
            self.overlay = None;
            self.pending = None;
            self.status = Status::DetectorTimeout;
            return None;
        }
        if self.stream != Some(f.stream) {
            self.clear();
            self.tracker.discontinuity();
            self.stream = Some(f.stream);
            self.previous = None;
            self.next = 0;
            self.last_advance = Some(f.now_ms);
        }
        if !f.visible {
            self.clear();
            self.last_advance = Some(f.now_ms);
            return None;
        }
        if !f.playing || self.previous == Some(f.media_ms) {
            let gap = f
                .now_ms
                .saturating_sub(self.last_advance.unwrap_or(f.now_ms));
            if gap > 1200 || !f.playing {
                self.clear()
            }
            if gap > 18_000 {
                self.status = Status::Stalled;
                self.pending = None
            }
            return None;
        }
        if self
            .previous
            .is_some_and(|prev| f.media_ms < prev || f.media_ms - prev > 3000)
        {
            self.clear();
            self.tracker.discontinuity();
            self.next = 0;
        }
        self.previous = Some(f.media_ms);
        self.last_advance = Some(f.now_ms);
        if self
            .overlay
            .as_ref()
            .is_some_and(|o| o.media_ms.abs_diff(f.media_ms) > 900)
        {
            self.overlay = None;
            self.status = Status::Waiting;
        }
        if self.pending.is_some() || f.now_ms < self.next {
            return None;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let ticket = Ticket {
            session: self.session,
            sequence: self.sequence,
            stream: f.stream,
            media_ms: f.media_ms,
            started: f.now_ms,
        };
        self.pending = Some(ticket);
        self.next = f
            .now_ms
            .saturating_add(1000_u64.div_ceil(u64::from(self.rate)));
        Some(ticket)
    }

    /// An absent result releases the slot after a failed or cancelled inference.
    pub fn complete(&mut self, t: Ticket, f: Frame, result: Option<Vec<Detection>>) -> bool {
        if self.pending != Some(t) {
            return false;
        }
        self.pending = None;
        if self.sequence != t.sequence
            || !f.visible
            || !f.playing
            || f.stream != t.stream
            || f.media_ms < t.media_ms
            || f.media_ms - t.media_ms > 900
            || f.now_ms < t.started
            || f.now_ms - t.started > 1200
        {
            return false;
        }
        let Some(detections) = result else {
            return false;
        };
        self.tracker.expire_inactive(t.media_ms as f64);
        let update = self.tracker.update(&detections, t.media_ms as f64);
        let total = self.tracker.tally();
        let recent_vehicles = self.recent.add(f.now_ms, total.vehicles);
        self.overlay = Some(Overlay {
            media_ms: t.media_ms,
            detections,
            update,
            total,
            recent_vehicles,
        });
        self.status = Status::Running;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_minute_window_retains_at_most_one_point_per_second_and_one_boundary() {
        let mut w = TrafficWindow::default();
        for i in 0..=9000 {
            assert_eq!(w.add(i * 1000, i), i.min(300));
            assert_eq!(w.add(i * 1000 + 500, i), i.min(300));
            assert!(w.0.len() <= 301);
        }
    }
}
