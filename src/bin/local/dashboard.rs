//! Keyless dashboard routes. Static directories never initiate requests.
use super::{JSON, Output, Query, timestamp};
use serde_json::{Value as V, json};
use std::sync::{LazyLock, Mutex};

fn records(data: &str) -> Vec<V> {
    serde_json::from_str(data).expect("checked dashboard directory")
}

static CHANNELS: LazyLock<Vec<V>> =
    LazyLock::new(|| records(include_str!("../../../assets/channels.json")));
static PORTS: LazyLock<Vec<V>> =
    LazyLock::new(|| records(include_str!("../../../assets/ports.json")));
static CHOKEPOINTS: LazyLock<Vec<V>> =
    LazyLock::new(|| records(include_str!("../../../assets/chokepoints.json")));

fn maritime(at: u64) -> V {
    let mut ports = PORTS.clone();
    for port in &mut ports {
        port["throughput"] = port["volume"].clone();
        // The original legacy text interpolates JS undefined. Cards use nullable throughput.
        port["volume"] = json!(format!(
            "{} | LIVE: 0 (WAITING: 0)",
            port["throughput"].as_str().unwrap_or("undefined")
        ));
        port["congestion"] = json!("NORMAL");
        port["dwell_time"] = json!("1-2 Days");
        port["ships_nearby"] = json!(0);
        port["ships_waiting"] = json!(0);
    }
    let mut passages = CHOKEPOINTS.clone();
    for point in &mut passages {
        point["share"] = point["traffic"].clone();
        point["traffic"] = json!(format!(
            "{} | LIVE SHIPS: 0",
            point["share"].as_str().unwrap_or_default()
        ));
        point["ships_nearby"] = json!(0);
    }
    json!({"ports":ports,"chokepoints":passages,"ships":[],
        "total_ports":ports.len(),"total_chokepoints":passages.len(),"total_ships":0,
        "timestamp":timestamp(at)})
}

#[derive(Default)]
struct Snapshot(Mutex<Option<(u64, String)>>);
impl Snapshot {
    fn get(&self, at: u64, ttl: u64, build: impl FnOnce() -> V) -> String {
        let mut slot = self.0.lock().unwrap();
        if let Some((start, body)) = slot.as_ref() {
            if (*start..start.saturating_add(ttl)).contains(&at) {
                return body.clone();
            }
        }
        let body = build().to_string();
        *slot = Some((at, body.clone()));
        body
    }
}

#[derive(Default)]
pub struct Dashboard {
    maritime: Snapshot,
    stats: Snapshot,
}
impl Dashboard {
    pub fn route(
        &self,
        path: &str,
        q: &Query,
        at: u64,
        cameras: Option<u64>,
        weather: Option<u64>,
    ) -> Option<Output> {
        let body=match path{
            "/api/live-news"=>json!({"feeds":&*CHANNELS,"total":CHANNELS.len(),
                "categories":["mainstream","government","finance","conflict","state"],"timestamp":timestamp(at)}).to_string(),
            "/api/maritime"=>self.maritime.get(at,5_000,||maritime(at)),
            "/api/stats"=>self.stats.get(at,30_000,||json!({
                "stats":{"flights":0,"sats":0,"cctv":cameras.unwrap_or(0),"weather":weather.unwrap_or(0),"nuclear":0,"incidents":0},
                "timestamp":timestamp(at)
            })),
            "/api/cloudflare-radar" if q.get("probe").is_some_and(|p|p=="1")=>json!({"configured":false,"source":"Cloudflare Radar"}).to_string(),
            "/api/cloudflare-radar"=>return Some((503,JSON,json!({"configured":false,"outages":[],"attack_origins":[],
                "error":"Cloudflare Radar not configured","hint":"The Rust server does not load Cloudflare credentials."}).to_string())),
            _=>return None
        };
        Some((200, JSON, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expiry_and_reversal() {
        let store = Snapshot::default();
        assert_eq!(store.get(4, 5, || json!(1)), "1");
        assert_eq!(store.get(8, 5, || panic!()), "1");
        assert_eq!(store.get(9, 5, || json!(2)), "2");
        assert_eq!(store.get(1, 5, || json!(3)), "3");
    }
    #[test]
    fn directories_are_keyless() {
        let d = Dashboard::default();
        let read = |path: &str| -> V {
            serde_json::from_str(&d.route(path, &Query::new(), 0, None, None).unwrap().2).unwrap()
        };
        assert_eq!(read("/api/live-news")["total"], 15);
        let m = read("/api/maritime");
        assert_eq!(m["total_ports"], 52);
        assert_eq!(m["total_chokepoints"], 10);
        assert_eq!(m["ships"], json!([]));
        assert_eq!(read("/api/stats")["stats"]["cctv"], 0);
        assert!(
            d.route("/api/unknown", &Query::new(), 0, None, None)
                .is_none()
        );
    }
}
