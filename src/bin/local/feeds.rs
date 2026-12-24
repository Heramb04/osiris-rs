use super::now;
use osiris_supervisor::{
    providers::Routes,
    service::{FEEDS, Monitor},
};
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

pub const ACTIVE: [&str; 5] = ["earthquakes", "rain", "space-weather", "radar", "weather"];
#[derive(Default)]
struct State {
    monitor: Monitor,
    replies: HashMap<&'static str, V>,
    failures: Vec<V>,
}
pub struct Feeds {
    state: Arc<Mutex<State>>,
    pub live: bool,
}

fn urls(id: &str, at: u64) -> Vec<(&'static str, String)> {
    match id {
        "weather" => vec![
            (
                "eonet",
                "https://eonet.gsfc.nasa.gov/api/v3/events?status=open&limit=100".into(),
            ),
            (
                "nws",
                "https://api.weather.gov/alerts/active?status=actual&message_type=alert".into(),
            ),
            ("gdacs", "https://www.gdacs.org/xml/rss.xml".into()),
        ],
        "earthquakes" => vec![(
            "main",
            "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/2.5_day.geojson".into(),
        )],
        "rain" => vec![(
            "main",
            "https://api.rainviewer.com/public/weather-maps.json".into(),
        )],
        "space-weather" => vec![
            (
                "kp",
                "https://services.swpc.noaa.gov/json/planetary_k_index_1m.json".into(),
            ),
            (
                "alerts",
                "https://services.swpc.noaa.gov/products/alerts.json".into(),
            ),
            (
                "flares",
                "https://services.swpc.noaa.gov/json/goes/primary/xray-flares-latest.json".into(),
            ),
        ],
        "radar" => {
            let s = at / 1000;
            vec![(
                "main",
                format!(
                    "https://api.ioda.inetintel.cc.gatech.edu/v2/outages/events?from={}&until={s}&entityType=country&limit=200",
                    s.saturating_sub(86400)
                ),
            )]
        }
        _ => vec![],
    }
}
fn fetch(agent: &ureq::Agent, url: &str) -> Result<V, &'static str> {
    let nws = url.starts_with("https://api.weather.gov/");
    let rss = url == "https://www.gdacs.org/xml/rss.xml";
    let mut res = agent
        .get(url)
        .header(
            "Accept",
            if nws {
                "application/geo+json"
            } else if rss {
                "application/rss+xml, application/xml, text/xml"
            } else {
                "*/*"
            },
        )
        .header(
            "User-Agent",
            "Osiris-RS/0.1 (https://github.com/Heramb04/osiris-rs)",
        )
        .call()
        .map_err(|e| {
            if matches!(e, ureq::Error::Timeout(_)) {
                "Request timed out"
            } else {
                "Connection failed"
            }
        })?;
    let code = res.status().as_u16();
    if !(200..=299).contains(&code) {
        return Ok(json!({"status":code}));
    }
    let b = res
        .body_mut()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| "Read failed or body too large")?;
    let body: V = if rss {
        let xml = String::from_utf8(b).map_err(|_| "Invalid RSS")?;
        if !xml.contains("<rss") && !xml.contains("<item>") {
            return Err("Invalid RSS");
        }
        V::String(xml)
    } else {
        let data: V = serde_json::from_slice(&b).map_err(|_| "Invalid JSON")?;
        if (nws && !data["features"].is_array())
            || (url.starts_with("https://eonet.gsfc.nasa.gov/") && !data["events"].is_array())
        {
            return Err("Missing weather records");
        }
        data
    };
    let mut result = json!({"status":code});
    result["body"] = body;
    Ok(result)
}
fn retry_transient(
    mut request: impl FnMut() -> Result<V, &'static str>,
    pause: impl FnOnce(),
) -> Result<V, &'static str> {
    let first = request();
    let transient = match &first {
        Ok(v) => matches!(v["status"].as_u64(), Some(502..=504)),
        Err(reason) => matches!(*reason, "Request timed out" | "Connection failed"),
    };
    if transient {
        pause();
        request()
    } else {
        first
    }
}
fn observation(id: &str, reply: &V, stale: bool) -> V {
    let b = &reply["body"];
    if reply["status"] != 200 {
        return json!({"failure":"http","code":reply["status"]});
    }
    json!({"count":if id=="rain"{json!(b["frames"].as_array().map(Vec::len))}else{b["total"].clone()},
           "source":b["source"],"error":b.get("error").is_some(),"stale":stale,"kp":b["kp_index"]})
}
impl State {
    fn poll(&mut self, at: u64) -> V {
        self.monitor
            .handle(&json!({"op":"poll","now":at,"hosts":self.failures}))
            .expect("valid poll")
    }
    fn record(&mut self, op: &str, generation: &V, results: Vec<V>) {
        self.monitor.handle(&json!({"op":op,"generation":generation,"now":now(),"results":results,"hosts":self.failures})).expect("ordered results");
    }
}
fn sweep(
    state: &Mutex<State>,
    catalog: &V,
    routes: &mut Routes,
    mut get: impl FnMut(&str) -> Result<V, &'static str>,
    live: bool,
) {
    let start = state.lock().unwrap().poll(now());
    if start["plan"].is_null() {
        return;
    }
    let generation = &start["generation"];
    let mut inactive = Vec::new();
    for (id, _) in FEEDS {
        if live && ACTIVE.contains(&id) {
            continue;
        }
        let data = if id == "cctv" {
            catalog.clone()
        } else if id == "maritime" {
            json!({"failure":"no-ais"})
        } else {
            json!({"failure":"off"})
        };
        inactive.push(json!({"id":id,"at":now(),"data":data}));
    }
    state
        .lock()
        .unwrap()
        .record(if live { "poll" } else { "finish" }, generation, inactive);
    if !live {
        return;
    }
    for (i, id) in ACTIVE.iter().copied().enumerate() {
        let mut sources = json!({});
        let mut errors = Vec::new();
        for (key, url) in urls(id, now()) {
            let detail = match get(&url) {
                Ok(body) => {
                    let code = body["status"].as_u64().unwrap_or(500);
                    sources[key] = body;
                    if (200..300).contains(&code) {
                        continue;
                    }
                    format!("HTTP {code}")
                }
                Err(s) => s.to_owned(),
            };
            let host = url.split('/').nth(2).unwrap_or("unknown");
            errors.push(
                json!({"name":host,"feed":id,"part":key,"state":"down","at":now(),"detail":detail}),
            );
        }
        let at = now();
        let reply = routes.get(id, &sources, at, 0);
        let stale =
            (id == "rain" && !routes.rain_fresh(at)) || (id == "weather" && routes.weather_stale());
        let mut data = observation(id, &reply, stale);
        if id == "weather" && !errors.is_empty() && !stale {
            data = if errors.len() == 3 {
                json!({"failure":"weather-unavailable"})
            } else {
                json!({"failure":"weather-partial","count":reply["body"]["total"]})
            };
        }
        if !errors.is_empty() && id == "space-weather" && !data["kp"].is_null() {
            data = json!({"failure":"incomplete-noaa"})
        }
        let mut s = state.lock().unwrap();
        s.failures.retain(|v| v["feed"] != id);
        s.failures.extend(errors);
        s.replies.insert(id, reply);
        s.record(
            if i + 1 == ACTIVE.len() {
                "finish"
            } else {
                "poll"
            },
            generation,
            vec![json!({"id":id,"at":at,"data":data})],
        );
    }
}
impl Feeds {
    pub fn new(live: bool, catalog: Option<&V>) -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let saved = catalog.cloned().unwrap_or_else(|| json!({"failure":"off"}));
        if live {
            let work = state.clone();
            thread::spawn(move || {
                let agent: ureq::Agent = ureq::Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(12)))
                    .https_only(true)
                    .http_status_as_error(false)
                    .max_redirects(0)
                    .build()
                    .into();
                let mut routes = Routes::default();
                loop {
                    sweep(
                        &work,
                        &saved,
                        &mut routes,
                        |url| {
                            retry_transient(
                                || fetch(&agent, url),
                                || thread::sleep(Duration::from_millis(750)),
                            )
                        },
                        true,
                    );
                    thread::sleep(Duration::from_secs(2));
                }
            });
        } else {
            sweep(
                &state,
                &saved,
                &mut Routes::default(),
                |_| unreachable!(),
                false,
            )
        }
        Self { state, live }
    }
    pub fn report(&self) -> V {
        let s = self.state.lock().unwrap();
        s.monitor.snapshot(now(), &s.failures)
    }
    pub fn count(&self, id: &str) -> Option<u64> {
        self.state.lock().unwrap().replies.get(id)?["body"]["total"].as_u64()
    }
    pub fn reply(&self, id: &str) -> V {
        self.state.lock().unwrap().replies.get(id).cloned().unwrap_or_else(||json!({"status":503,"body":{"error":if self.live{"First refresh pending"}else{"Offline mode. Start with --live to contact public providers."}}}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_only_transient_errors_once() {
        for status in [200, 403, 404, 429, 502, 503, 504] {
            let mut n = 0;
            let value = retry_transient(
                || {
                    n += 1;
                    Ok(json!({"status":status}))
                },
                || {},
            )
            .unwrap();
            assert_eq!(value["status"], status);
            assert_eq!(n, if status >= 502 { 2 } else { 1 });
        }
        let mut calls = 0;
        let ok = retry_transient(
            || {
                calls += 1;
                if calls == 1 {
                    Err("Request timed out")
                } else {
                    Ok(json!(true))
                }
            },
            || {},
        )
        .unwrap();
        assert_eq!(ok, true);
        assert_eq!(calls, 2);
    }
    #[test]
    fn weather_health_exposes_partial_and_total_outages() {
        for (answer, want) in [(true, "partial"), (false, "down")] {
            let state = Mutex::new(State::default());
            sweep(
                &state,
                &json!({"failure":"off"}),
                &mut Routes::default(),
                |url| {
                    if answer && url.contains("weather.gov") {
                        Ok(json!({"status":200,"body":{"features":[]}}))
                    } else {
                        Err("Request timed out")
                    }
                },
                true,
            );
            let report = state.lock().unwrap().monitor.snapshot(now(), &[]);
            assert_eq!(report["checks"][2]["state"], want);
        }
    }
    #[test]
    fn fixture_sweep() {
        let s = Mutex::new(State::default());
        let mut calls = 0;
        sweep(
            &s,
            &json!({"failure":"off"}),
            &mut Routes::default(),
            |url| {
                calls += 1;
                assert!(url.starts_with("https://"));
                if url.contains("planetary") {
                    return Err("Request timed out");
                }
                if url.contains("rainviewer") {
                    return Ok(json!({"status":503}));
                }
                Ok(json!({"status":200,"body":{"features":[],"data":[]}}))
            },
            true,
        );
        assert_eq!(calls, 9);
        let feeds = Feeds {
            state: Arc::new(s),
            live: true,
        };
        let r = feeds.report();
        assert_eq!(r["running"], false);
        assert_eq!(r["hosts"].as_array().unwrap().len(), 2);
        assert_eq!(r["checks"][3]["state"], "ok");
        assert_eq!(r["checks"][7]["state"], "partial");
        assert_eq!(r["checks"][10]["state"], "down");
        assert_eq!(r["checks"][14]["state"], "ok");
        assert_eq!(feeds.reply("rain")["status"], 502);
    }
}
