//! Camera watch state. No pixel buffers, network access, decoding or inference.
const GONE_MS: f64 = 2000.;
const STILL: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Label {
    Person,
    Bicycle,
    Car,
    Motorcycle,
    Airplane,
    Bus,
    Train,
    Truck,
    Boat,
}
pub const LABELS: [Label; 9] = [
    Label::Person,
    Label::Bicycle,
    Label::Car,
    Label::Motorcycle,
    Label::Airplane,
    Label::Bus,
    Label::Train,
    Label::Truck,
    Label::Boat,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Vehicle,
    Person,
}
impl Label {
    fn kind(self) -> Option<Kind> {
        match self {
            Self::Car | Self::Motorcycle | Self::Truck | Self::Bus => Some(Kind::Vehicle),
            Self::Person => Some(Kind::Person),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Detection {
    pub label: Label,
    pub score: f64,
    /// Left, top, width and height in source pixels.
    pub rect: [f64; 4],
}
impl Detection {
    fn centre(self) -> [f64; 2] {
        let [x, y, w, h] = self.rect;
        [x + w / 2., y + h / 2.]
    }
    fn length(self) -> f64 {
        self.rect[2].max(self.rect[3]).max(1.)
    }
}
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tally {
    pub counts: [u64; 9],
    pub vehicles: u64,
    pub people: u64,
    pub moving: u64,
    pub standing: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Update {
    pub numbers: Vec<Option<u64>>,
    pub fresh: Vec<usize>,
}

struct Track {
    kind: Kind,
    number: Option<u64>,
    last: Detection,
    origin: [f64; 2],
    at: f64,
    velocity: Option<[f64; 2]>,
    travel: f64,
    // Preserve first-observation order when equally weighted labels tie.
    votes: Vec<(Label, f64)>,
}
impl Track {
    fn standing(&self) -> bool {
        self.number.is_some() && self.travel < STILL
    }
    fn cost(&self, d: Detection, at: f64) -> Option<f64> {
        if d.label.kind() != Some(self.kind) || at <= self.at {
            return None;
        }
        let length = self.last.length();
        if !(1. / 2.2..=2.2).contains(&(d.length() / length)) {
            return None;
        }
        let dt = at - self.at;
        let parked = self.standing() && dt > GONE_MS;
        let lead = if parked { 0. } else { dt.min(GONE_MS) };
        let limit = if parked {
            STILL
        } else if self.velocity.is_some() {
            0.8 + lead / 1000.
        } else {
            (0.8 + 5. * (lead / 1000.)).min(4.)
        };
        let [x, y] = d.centre();
        let [px, py] = self.last.centre();
        let [vx, vy] = self.velocity.unwrap_or_default();
        let off = (x - (px + vx * lead)).hypot(y - (py + vy * lead)) / length;
        (off <= limit).then_some(off / limit)
    }
    fn observe(&mut self, d: Detection, at: f64) {
        let [x, y] = d.centre();
        let [px, py] = self.last.centre();
        let dt = at - self.at;
        let (vx, vy) = ((x - px) / dt, (y - py) / dt);
        self.velocity = Some(match self.velocity {
            Some([a, b]) => [(a + vx) / 2., (b + vy) / 2.],
            None => [vx, vy],
        });
        self.last = d;
        self.at = at;
        if let Some((_, score)) = self.votes.iter_mut().find(|(l, _)| *l == d.label) {
            *score += d.score;
        } else {
            self.votes.push((d.label, d.score));
        }
        self.travel = self
            .travel
            .max((x - self.origin[0]).hypot(y - self.origin[1]) / d.length());
    }
    fn add_to(&self, out: &mut Tally) {
        if self.number.is_none() {
            return;
        }
        let mut best = self.votes[0];
        for &vote in &self.votes[1..] {
            if vote.1 > best.1 {
                best = vote
            }
        }
        out.counts[best.0 as usize] += 1;
        match self.kind {
            Kind::Vehicle => {
                out.vehicles += 1;
                if self.standing() {
                    out.standing += 1
                } else {
                    out.moving += 1
                }
            }
            Kind::Person => out.people += 1,
        }
    }
}

#[derive(Default)]
pub struct Tracker {
    active: Vec<Track>,
    // No history of departed rectangles is needed for the cumulative counts.
    departed: Tally,
    vehicle: u64,
    person: u64,
}
impl Tracker {
    pub fn update(&mut self, detections: &[Detection], at_ms: f64) -> Update {
        let mut pairs = Vec::new();
        for (j, &d) in detections.iter().enumerate() {
            if d.label.kind().is_none() {
                continue;
            }
            for (i, t) in self.active.iter().enumerate() {
                if let Some(cost) = t.cost(d, at_ms) {
                    pairs.push((cost, i, j))
                }
            }
        }
        // Stable ordering is observable when several candidates are equally close.
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut matched = vec![false; self.active.len()];
        let mut numbers = vec![None; detections.len()];
        let mut fresh = Vec::new();
        for (_, i, j) in pairs {
            if matched[i] || numbers[j].is_some() {
                continue;
            }
            matched[i] = true;
            let t = &mut self.active[i];
            t.observe(detections[j], at_ms);
            if t.number.is_none() {
                let n = match t.kind {
                    Kind::Vehicle => &mut self.vehicle,
                    Kind::Person => &mut self.person,
                };
                *n += 1;
                t.number = Some(*n);
                fresh.push(j);
            }
            numbers[j] = t.number;
        }
        self.active.retain(|t| {
            if at_ms - t.at <= GONE_MS || t.standing() {
                return true;
            }
            t.add_to(&mut self.departed);
            false
        });
        for (j, &d) in detections.iter().enumerate() {
            let Some(kind) = d.label.kind() else { continue };
            if numbers[j].is_none() {
                self.active.push(Track {
                    kind,
                    number: None,
                    last: d,
                    origin: d.centre(),
                    at: at_ms,
                    velocity: None,
                    travel: 0.,
                    votes: vec![(d.label, d.score)],
                });
            }
        }
        Update { numbers, fresh }
    }

    pub fn tally(&self) -> Tally {
        let mut out = self.departed.clone();
        for t in &self.active {
            t.add_to(&mut out)
        }
        out
    }

    /// Only continuous sessions can outlast the two-minute retention horizon.
    pub(crate) fn expire_inactive(&mut self, at_ms: f64) {
        self.active.retain(|t| {
            if at_ms - t.at < 120_000. {
                return true;
            }
            t.add_to(&mut self.departed);
            false
        });
    }

    /// Keep cumulative counts, but never match boxes across a seek or source gap.
    pub fn discontinuity(&mut self) {
        self.departed = self.tally();
        self.active.clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Still,
    Video,
}
pub fn source_of(has_id: bool, format: &str, feed: bool, stream: bool) -> Option<Source> {
    match format {
        "" | "jpg" | "mp4" if has_id && feed => Some(Source::Still),
        "hls" if has_id && stream => Some(Source::Video),
        _ => None,
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Sample { tiles: bool },
    Wait(u64),
    Done,
}
/// All wall-clock inputs are elapsed milliseconds since the request began.
/// The caller still owns video decoding and the snapshot overlay.
pub struct Watch {
    source: Source,
    duration: u64,
    next: u64,
    samples: u64,
    previous: Option<u64>,
    finished: bool,
    pending: bool,
}
impl Watch {
    pub fn new(source: Source, seconds: f64) -> Self {
        Self {
            source,
            duration: seconds.round().clamp(0., 60.) as u64 * 1000,
            next: 0,
            samples: 0,
            previous: None,
            finished: false,
            pending: false,
        }
    }
    pub fn poll(&mut self, elapsed: u64, media_us: u64) -> Step {
        if self.finished {
            return Step::Done;
        }
        if self.pending {
            return Step::Wait(1);
        }
        if elapsed < self.next {
            return Step::Wait(self.next - elapsed);
        }
        let watch_video = self.duration > 0 && self.source == Source::Video;
        if watch_video && self.previous == Some(media_us) {
            if elapsed >= self.duration {
                self.finished = true;
                return Step::Done;
            }
            self.next = elapsed.saturating_add(250);
            return Step::Wait(250);
        }
        self.previous = Some(media_us);
        self.pending = true;
        Step::Sample {
            tiles: !watch_video,
        }
    }
    pub fn complete(&mut self, elapsed: u64) {
        if !self.pending || self.finished {
            return;
        }
        self.pending = false;
        self.samples += 1;
        self.finished = elapsed >= self.duration;
        self.next = self.samples
            * if self.source == Source::Video {
                250
            } else {
                5000
            };
    }
    pub fn stop(&mut self) {
        self.finished = true;
    }
}
