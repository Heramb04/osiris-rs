//! Feed health state machine. Time comes from the adapter so tests can replay
//! the installed app's exact response sequence without sleeping or using a network.
use crate::health::{Check, Feed, History, Observation, State, classify};
use serde_json::{Value, json};
use std::collections::HashSet;

const POLL: u64 = 300_000;
const MANUAL: u64 = 60_000;
const OVERDUE: u64 = POLL + 120_000;
const HOST_TTL: u64 = 600_000;
pub const FEEDS: [(&str, &str); 17] = [
    ("intel", "Entity service"),
    ("news", "News"),
    ("weather", "Weather alerts"),
    ("earthquakes", "Earthquakes"),
    ("flights", "Aircraft"),
    ("satellites", "Satellites"),
    ("fires", "Wildfires"),
    ("space-weather", "Space weather"),
    ("markets", "Market quotes"),
    ("gdelt-events", "Global events"),
    ("rain", "Rain radar"),
    ("air-quality", "Air quality"),
    ("maritime", "Ship positions"),
    ("cctv", "Camera catalogue"),
    ("radar", "Internet outages"),
    ("conflicts", "Conflict headlines"),
    ("cloudflare-radar", "Cloudflare Radar"),
];

fn check_for(feed: Feed, v: &Value) -> Check {
    if let Some(reason) = v["failure"].as_str() {
        return match reason {
            "no-ais" if feed == Feed::Maritime => {
                Check::new(State::Off, "Needs an AIS key · ports remain available")
            }
            "weather-partial" if feed == Feed::Weather => Check::new(
                State::Partial,
                format!(
                    "{} records · Some weather providers unavailable",
                    v["count"].as_u64().unwrap_or(0)
                ),
            ),
            "weather-unavailable" if feed == Feed::Weather => {
                Check::new(State::Down, "All weather providers unavailable")
            }
            "incomplete-noaa" => Check::new(State::Partial, "Some NOAA products unavailable"),
            "off" => Check::new(State::Off, "Disabled in this runtime"),
            "timeout" => Check::new(State::Down, "Request timed out"),
            "json" => Check::new(State::Down, "Invalid JSON"),
            "http" => Check::new(
                State::Down,
                format!("HTTP {}", v["code"].as_u64().unwrap_or(500)),
            ),
            _ => Check::new(State::Down, "Connection failed"),
        };
    }
    let flag = |key: &str| v[key].as_bool().unwrap_or(false);
    let pending = v["pending"]
        .as_array()
        .and_then(|rows| rows.iter().map(Value::as_str).collect::<Option<Vec<_>>>());
    classify(
        feed,
        &Observation {
            invalid: !v.is_object() || flag("invalid"),
            error: flag("error"),
            stale: flag("stale"),
            source: v["source"].as_str().unwrap_or_default(),
            age_ms: v["age"].as_i64(),
            count: v["count"].as_u64(),
            degraded: flag("degraded"),
            index_ready: flag("ready"),
            kp: v["kp"].as_f64(),
            regions: v["regions"].as_u64().and_then(|n| n.try_into().ok()),
            pending,
            configured: flag("configured"),
            headlines: flag("headlines"),
        },
    )
}

#[derive(Default)]
pub struct Monitor {
    history: History,
    generation: u64,
    pending: HashSet<Feed>,
    running: bool,
    last: u64,
    next: u64,
    retry: u64,
}
impl Monitor {
    fn begin(&mut self, now: u64) {
        self.generation = self.generation.wrapping_add(1);
        self.pending = FEEDS
            .iter()
            .map(|(id, _)| Feed::parse(id).expect("known feed"))
            .collect();
        self.running = true;
        self.last = now;
        self.next = now.saturating_add(POLL);
    }
    fn reports(&self, now: u64) -> Vec<Value> {
        FEEDS
            .iter()
            .map(|(id, name)| {
                let Some(entry) = self.history.get(Feed::parse(id).expect("known feed")) else {
                    return json!({"name":name,"state":"waiting","detail":"Checking…","at":0});
                };
                let late =
                    entry.latest.state == State::Ok && now.saturating_sub(entry.at) > OVERDUE;
                let state = if late {
                    "stale"
                } else {
                    entry.latest.state.name()
                };
                let detail = if late {
                    "Check overdue"
                } else {
                    entry.latest.detail.as_ref()
                };
                let mut row = json!({"name":name,"state":state,"detail":detail,"at":entry.at});
                if let Some(good) = entry.last_success {
                    row["good"] = json!(good)
                }
                row
            })
            .collect()
    }
    /// Read status without scheduling a sweep or taking ownership of its plan.
    pub fn snapshot(&self, now: u64, hosts: &[Value]) -> Value {
        let failures: Vec<_> = hosts
            .iter()
            .rev()
            .filter(|h| {
                matches!(h["state"].as_str(), Some("down" | "partial" | "stale"))
                    && h["at"]
                        .as_u64()
                        .is_some_and(|at| now.saturating_sub(at) < HOST_TTL)
            })
            .collect();
        json!({"checks":self.reports(now),"hosts":failures,"running":self.running,
                    "next":self.next,"manualAt":self.last.saturating_add(MANUAL),"network":self.retry>0,"at":now})
    }
    /// Wire messages are local, ordered, bounded and contain no credentials or response bodies.
    pub fn handle(&mut self, msg: &Value) -> Result<Value, &'static str> {
        let now = msg["now"].as_u64().ok_or("bad clock")?;
        let hosts = msg["hosts"].as_array().map_or(&[][..], Vec::as_slice);
        if hosts.len() > 500 {
            return Err("excess hosts");
        }
        // Validate the complete batch before exposing intermediate progress.
        if let Some(rows) = msg.get("results") {
            let rows = rows.as_array().ok_or("bad results")?;
            if rows.len() > FEEDS.len()
                || !self.running
                || msg["generation"].as_u64() != Some(self.generation)
                || !matches!(msg["op"].as_str(), Some("poll" | "finish"))
            {
                return Err("invalid sweep");
            }
            let mut remaining = self.pending.clone();
            let mut updates = Vec::with_capacity(rows.len());
            for row in rows {
                let feed = row["id"]
                    .as_str()
                    .and_then(Feed::parse)
                    .ok_or("unknown feed")?;
                let at = row["at"].as_u64().ok_or("missing timestamp")?;
                if !remaining.remove(&feed) {
                    return Err("duplicate result");
                }
                updates.push((feed, at, check_for(feed, &row["data"])));
            }
            if msg["op"] == "finish" && !remaining.is_empty() {
                return Err("incomplete sweep");
            }
            self.pending = remaining;
            for (feed, at, check) in updates {
                self.history.record(feed, at, check);
            }
        }
        match msg["op"].as_str() {
            Some("poll") => {
                let manual = msg["refresh"] == true && now.saturating_sub(self.last) >= MANUAL;
                let start = !self.running && (now >= self.next || manual);
                if start {
                    self.begin(now)
                }
                let report = self.snapshot(now, hosts);
                let plan = start.then(|| FEEDS.map(|(id, _)| id));
                Ok(json!({"report":report,"plan":plan,"generation":self.generation}))
            }
            Some("finish")
                if !self.running || msg["generation"].as_u64() != Some(self.generation) =>
            {
                Err("expired sweep")
            }
            Some("finish") => {
                if !self.pending.is_empty() {
                    return Err("incomplete sweep");
                }
                let affected: HashSet<_> = hosts
                    .iter()
                    .filter(|h| {
                        h["state"] == "down"
                            && h["at"].as_u64().is_some_and(|at| at >= self.last)
                            && matches!(
                                h["detail"].as_str(),
                                Some("Network unreachable" | "Temporary DNS lookup failure")
                            )
                    })
                    .filter_map(|h| h["name"].as_str())
                    .collect();
                self.retry = if affected.len() >= 3 {
                    (self.retry * 2).clamp(15_000, 60_000)
                } else {
                    0
                };
                if self.retry > 0 {
                    self.next = now.saturating_add(self.retry)
                }
                self.running = false;
                Ok(json!(true))
            }
            _ => Err("unknown operation"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn poll(m: &mut Monitor, now: u64) -> Value {
        m.handle(&json!({"op":"poll","now":now})).unwrap()
    }
    #[test]
    fn rejects_incomplete_duplicate_and_wrong_generation() {
        let mut m = Monitor::default();
        let first = poll(&mut m, 1_000_000);
        assert_eq!(first["plan"].as_array().unwrap().len(), 17);
        assert_eq!(poll(&mut m, 1_000_001)["plan"], Value::Null);
        assert!(
            m.handle(&json!({"op":"finish","now":1_000_010,"generation":1}))
                .is_err()
        );
        let one = json!({"id":"news","at":1_000_011,"data":{"count":3}});
        let mut row = json!({"op":"poll","now":1_000_011,"generation":2,"results":[one]});
        assert!(m.handle(&row).is_err());
        row["generation"] = json!(1);
        row["results"] = json!([one, one]);
        assert!(m.handle(&row).is_err());
        assert_eq!(
            poll(&mut m, 1_000_011)["report"]["checks"][1]["state"],
            "waiting"
        );
        row["results"] = json!([one]);
        m.handle(&row).unwrap();
        assert!(m.handle(&row).is_err());
        let results = poll(&mut m, 1_000_012);
        assert_eq!(results["report"]["checks"][1]["good"], 1_000_011);
        assert_eq!(results["report"]["checks"][1]["state"], "ok");
    }
    #[test]
    fn expiry_is_a_projection_until_the_next_result() {
        let mut m = Monitor::default();
        m.history
            .record(Feed::News, 1000, Check::new(State::Ok, "current"));
        assert_eq!(m.reports(421_000)[1]["state"], "ok");
        assert_eq!(m.reports(421_001)[1]["detail"], "Check overdue");
        assert_eq!(m.history.get(Feed::News).unwrap().latest.state, State::Ok);
    }
    #[test]
    fn old_hosts_are_hidden_in_reverse_update_order() {
        let mut m = Monitor::default();
        let r=m.handle(&json!({"op":"poll","now":700_000,"hosts":[
            {"name":"expired","state":"down","at":100_000},{"name":"one","state":"down","at":100_001},
            {"name":"fixed","state":"ok","at":100_002},{"name":"two","state":"partial","at":100_003}
        ]})).unwrap();
        let h = r["report"]["hosts"].as_array().unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(h[0]["name"], "two");
        assert_eq!(h[1]["name"], "one");
    }
}
