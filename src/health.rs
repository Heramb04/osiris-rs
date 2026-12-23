//! Typed health observations. Network clients must validate and normalize before dispatch.
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feed {
    Intel,
    News,
    Weather,
    Earthquakes,
    Flights,
    Satellites,
    Fires,
    SpaceWeather,
    Markets,
    GlobalEvents,
    Rain,
    AirQuality,
    Maritime,
    Cctv,
    Radar,
    Conflicts,
    CloudflareRadar,
}
impl Feed {
    pub fn parse(id: &str) -> Option<Self> {
        use Feed::*;
        Some(match id {
            "intel" => Intel,
            "news" => News,
            "weather" => Weather,
            "earthquakes" => Earthquakes,
            "flights" => Flights,
            "satellites" => Satellites,
            "fires" => Fires,
            "space-weather" => SpaceWeather,
            "markets" => Markets,
            "gdelt-events" => GlobalEvents,
            "rain" => Rain,
            "air-quality" => AirQuality,
            "maritime" => Maritime,
            "cctv" => Cctv,
            "radar" => Radar,
            "conflicts" => Conflicts,
            "cloudflare-radar" => CloudflareRadar,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ok,
    Partial,
    Down,
    Stale,
    Off,
    Waiting,
}
impl State {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Partial => "partial",
            Self::Down => "down",
            Self::Stale => "stale",
            Self::Off => "off",
            Self::Waiting => "waiting",
        }
    }
    pub fn problem(self) -> bool {
        matches!(self, Self::Partial | Self::Down | Self::Stale)
    }
}

#[derive(Default, Debug)]
pub struct Observation<'a> {
    pub invalid: bool,
    pub error: bool,
    pub stale: bool,
    pub age_ms: Option<i64>,
    pub source: &'a str,
    pub count: Option<u64>,
    pub degraded: bool,
    pub index_ready: bool,
    pub kp: Option<f64>,
    pub regions: Option<usize>,
    pub pending: Option<Vec<&'a str>>,
    pub configured: bool,
    pub headlines: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub state: State,
    pub detail: Cow<'static, str>,
}
impl Check {
    pub fn new(state: State, detail: impl Into<Cow<'static, str>>) -> Self {
        Self {
            state,
            detail: detail.into(),
        }
    }
}

fn grouped(n: u64) -> String {
    let mut s = n.to_string();
    let mut pos = s.len();
    while pos > 3 {
        pos -= 3;
        s.insert(pos, ',');
    }
    s
}

pub fn classify(id: Feed, d: &Observation<'_>) -> Check {
    use Feed::*;
    use State::*;
    let check = |state, detail: &'static str| Check::new(state, detail);
    if d.invalid {
        return check(Down, "Invalid reply");
    }
    if d.error {
        return check(Down, "The source reported an error");
    }
    let source = d.source.to_ascii_lowercase();
    if d.stale
        || source.contains("stale")
        || (id != Cctv && d.age_ms.is_some_and(|t| t > 3_600_000))
    {
        return check(Stale, "Showing an older response");
    }
    match id {
        Intel => {
            return match d.count {
                Some(n) if d.index_ready && n > 0 => {
                    Check::new(Ok, format!("{} indexed entries", grouped(n)))
                }
                _ => check(Partial, "Index unavailable or refresh failed"),
            };
        }
        SpaceWeather => {
            return match d.kp {
                Some(k) if k.is_finite() => Check::new(Ok, format!("Kp {k}")),
                _ => check(Partial, "Missing NOAA Kp reading"),
            };
        }
        Cctv => {
            let (Some(total), Some(regions), Some(pending)) =
                (d.count, d.regions, d.pending.as_ref())
            else {
                return check(Down, "No camera catalogue");
            };
            if total == 0 || pending.len() > regions {
                return check(Down, "No camera catalogue");
            }
            let mut detail = format!(
                "{} entries · {}/{regions} regions",
                grouped(total),
                regions - pending.len()
            );
            if pending.is_empty() {
                return Check::new(Ok, detail);
            }
            detail.push_str(" · Missing: ");
            detail.push_str(&pending.join(", "));
            return Check::new(Partial, detail);
        }
        CloudflareRadar => {
            return if d.configured {
                check(Ok, "Credentials configured only")
            } else {
                check(Off, "Needs a Radar API token")
            };
        }
        _ => {}
    }
    let Some(n) = d.count else {
        return check(Down, "Unexpected response format");
    };
    if id == Fires && (n == 0 || matches!(d.source, "Unknown" | "NASA-EONET")) {
        return check(Partial, "FIRMS unavailable · no verified wildfire data");
    }
    if id == Radar && source.contains("offline") {
        return check(Down, "IODA offline");
    }
    if n == 0 && !matches!(id, Weather | Earthquakes | Radar | Fires) {
        return check(Partial, "No records returned");
    }
    if id == Conflicts && !d.headlines {
        return check(Partial, "Reference zones only · no headlines");
    }
    if id == Flights && n < 100 {
        return Check::new(Partial, format!("{n} aircraft · limited coverage"));
    }
    if d.degraded {
        return check(Partial, "Some providers did not respond");
    }
    let suffix = if id == AirQuality {
        " · Sensor.Community"
    } else {
        ""
    };
    Check::new(Ok, format!("{} records{suffix}", grouped(n)))
}

#[derive(Debug)]
pub struct Entry {
    pub latest: Check,
    pub at: u64,
    pub last_success: Option<u64>,
}

/// One entry per feed. An older request finishing late cannot overwrite a new result.
#[derive(Default)]
pub struct History(HashMap<Feed, Entry>);
impl History {
    pub fn get(&self, id: Feed) -> Option<&Entry> {
        self.0.get(&id)
    }
    pub fn record(&mut self, id: Feed, at: u64, latest: Check) {
        let previous = self.get(id);
        if previous.is_some_and(|p| p.at > at) {
            return;
        }
        let last_success = if latest.state == State::Ok {
            Some(at)
        } else {
            previous.and_then(|p| p.last_success)
        };
        self.0.insert(
            id,
            Entry {
                latest,
                at,
                last_success,
            },
        );
    }
}

/// Call with the current per-host status rows from the most recent sweep.
pub fn network_issue<'a>(rows: impl IntoIterator<Item = (&'a str, &'a Entry)>, since: u64) -> bool {
    let mut affected = HashSet::new();
    for (host, e) in rows {
        if e.latest.state == State::Down
            && e.at >= since
            && matches!(
                e.latest.detail.as_ref(),
                "Temporary DNS lookup failure" | "Network unreachable"
            )
        {
            affected.insert(host);
            if affected.len() >= 3 {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_own_success_clears_a_failure() {
        let mut h = History::default();
        let save = |h: &mut History, f, t, state| h.record(f, t, Check::new(state, ""));
        save(&mut h, Feed::News, 10, State::Ok);
        save(&mut h, Feed::News, 20, State::Down);
        save(&mut h, Feed::Earthquakes, 21, State::Ok);
        save(&mut h, Feed::News, 15, State::Ok);
        let failed = h.get(Feed::News).unwrap();
        assert_eq!(failed.last_success, Some(10));
        assert_eq!(failed.latest.state, State::Down);
        save(&mut h, Feed::News, 22, State::Stale);
        assert_eq!(h.get(Feed::News).unwrap().last_success, Some(10));
        save(&mut h, Feed::News, 23, State::Ok);
        assert_eq!(h.get(Feed::News).unwrap().last_success, Some(23));
    }
    #[test]
    fn group_distinct_recent_network_failures_only() {
        let e = |detail| Entry {
            latest: Check::new(State::Down, detail),
            at: 10,
            last_success: None,
        };
        let dns = e("Temporary DNS lookup failure");
        let net = e("Network unreachable");
        let http = e("HTTP 403");
        let rows = [("a", &dns), ("b", &net), ("c", &net)];
        assert!(network_issue(rows, 10));
        assert!(!network_issue(rows, 11));
        assert!(!network_issue(
            [rows[0], rows[0], rows[1], ("c", &http)],
            10
        ));
    }
    #[test]
    fn invalid_numbers_and_impossible_regions_are_rejected() {
        let obs = Observation {
            kp: Some(f64::NAN),
            regions: Some(0),
            pending: Some(vec!["test"]),
            count: Some(5),
            ..Default::default()
        };
        assert_eq!(classify(Feed::SpaceWeather, &obs).state, State::Partial);
        assert_eq!(classify(Feed::Cctv, &obs).state, State::Down);
        assert_eq!(grouped(u64::MAX), "18,446,744,073,709,551,615");
        assert!(!State::Off.problem());
        assert!(State::Partial.problem());
    }
}
