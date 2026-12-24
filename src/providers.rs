//! Provider response transformations. Upstream I/O is isolated in the executable.
mod weather;
use serde_json::{Value as V, json};
use std::sync::LazyLock;
use time::OffsetDateTime;

pub fn timestamp(ms: u64) -> String {
    let t = OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .unwrap_or(OffsetDateTime::UNIX_EPOCH);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second(),
        t.millisecond()
    )
}

fn reply(status: u16, cache: Option<&str>, body: V) -> V {
    json!({"status":status,"cache":cache,"body":body})
}
fn entries(v: &V) -> &[V] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn copied(out: &mut V, src: &V, fields: &[(&str, &str)]) {
    for &(dest, key) in fields {
        if let Some(v) = src.get(key) {
            out[dest] = v.clone()
        }
    }
}
fn valid(source: &V) -> bool {
    matches!(source["status"].as_u64(), Some(200..=299))
}
pub fn health(now: u64, uptime: u64) -> V {
    reply(
        200,
        None,
        json!({"status":"serving","scope":"process","feed_health":"/api/health/feeds","checks_performed":"none",
        "detail":"The application process is up and answering requests. Upstream feed availability is not checked by this endpoint — query the individual routes for that.",
        "platform":"OSIRIS","version":"1.0.0","uptime_seconds":uptime,"timestamp":timestamp(now),
        "geocoder":{"served":0,"fromCache":0,"sent":0,"refused":0,"failed":0,"cached":0,"active":0,"queued":0,"configured":false,"shared":null}}),
    )
}

fn earthquakes(source: &V, now: u64) -> V {
    let features = &source["body"]["features"];
    if source.is_null() || (valid(source) && !features.is_null() && !features.is_array()) {
        return reply(
            500,
            None,
            json!({"earthquakes":[],"error":"Failed to fetch earthquake data"}),
        );
    }
    if !valid(source) {
        return reply(
            200,
            None,
            json!({"earthquakes":[],"error":"USGS unavailable"}),
        );
    }
    let mut rows = Vec::new();
    for item in entries(features) {
        if item.is_null() {
            return reply(
                500,
                None,
                json!({"earthquakes":[],"error":"Failed to fetch earthquake data"}),
            );
        }
        let mut r = json!({});
        copied(&mut r, item, &[("id", "id")]);
        let point = &item["geometry"]["coordinates"];
        for (i, name) in ["lng", "lat", "depth"].iter().enumerate() {
            if point.is_null() {
                r[name] = json!(0)
            } else if let Some(v) = point.get(i) {
                r[name] = v.clone()
            }
        }
        copied(
            &mut r,
            &item["properties"],
            &[
                ("magnitude", "mag"),
                ("place", "place"),
                ("time", "time"),
                ("url", "url"),
                ("tsunami", "tsunami"),
                ("type", "type"),
                ("felt", "felt"),
                ("alert", "alert"),
            ],
        );
        rows.push(r);
    }
    reply(
        200,
        Some("public, s-maxage=60, stale-while-revalidate=120"),
        json!({"total":rows.len(),"earthquakes":rows,"timestamp":timestamp(now)}),
    )
}
static CENTROIDS: LazyLock<V> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../fixtures/centroids.json")).expect("country fixture")
});
fn outages(source: &V, now: u64) -> V {
    let data = &source["body"]["data"];
    if source.is_null() || (valid(source) && !data.is_null() && !data.is_array()) {
        return reply(
            500,
            None,
            json!({"outages":[],"total":0,"error":"IODA unavailable"}),
        );
    }
    if !valid(source) {
        return reply(
            200,
            None,
            json!({"outages":[],"total":0,"timestamp":timestamp(now),"source":"IODA (offline)"}),
        );
    }
    let mut rows = Vec::new();
    for item in entries(data) {
        let Some(code) = item["location"].as_str().and_then(|s| s.split('/').nth(1)) else {
            continue;
        };
        let Some(point) = CENTROIDS.get(code) else {
            continue;
        };
        let i = rows.len();
        let jitter = |factor: f64| (i as f64 * factor % 200. - 100.) / 100. * 2.;
        let start = item["start"].as_i64().unwrap_or_default();
        let mut row = json!({"id":format!("ioda-{code}-{i}"),"country":code,"code":code,
            "lng":point[0].as_f64().unwrap()+jitter(137.5),"lat":point[1].as_f64().unwrap()+jitter(251.3),
            "score":if item["score"].is_null(){json!(0)}else{item["score"].clone()},
            "level":item["severity"].as_str().filter(|s|!s.is_empty()).unwrap_or("unknown"),
            "until":(start!=0).then(||start.saturating_add(item["duration"].as_i64().unwrap_or(0))),
            "datasource":item["datasource"].as_str().unwrap_or_default().replace('_'," ")});
        copied(&mut row, item, &[("from", "start")]);
        rows.push(row);
    }
    reply(
        200,
        Some("public, s-maxage=300, stale-while-revalidate=600"),
        json!({"outages":rows,"total":rows.len(),"timestamp":timestamp(now),"source":"IODA — Georgia Tech Internet Outage Detection"}),
    )
}

fn solar(sources: &V, now: u64) -> V {
    let latest = entries(&sources["kp"]["body"]).last().unwrap_or(&V::Null);
    let raw = if latest["kp_index"].is_null() {
        &latest["Kp"]
    } else {
        &latest["kp_index"]
    };
    let kp = raw
        .as_f64()
        .or_else(|| raw.as_str()?.trim().parse().ok())
        .filter(|n| n.is_finite());
    let (level, colour) = match kp {
        None => ("Unknown", "#555555"),
        Some(x) if x >= 8. => ("Extreme (G5)", "#FF1744"),
        Some(x) if x >= 7. => ("Severe (G4)", "#FF3D3D"),
        Some(x) if x >= 6. => ("Strong (G3)", "#FF9500"),
        Some(x) if x >= 5. => ("Moderate (G2)", "#FFD700"),
        Some(x) if x >= 4. => ("Minor (G1)", "#FFD700"),
        Some(x) if x >= 3. => ("Unsettled", "#D4AF37"),
        _ => ("Quiet", "#00E676"),
    };
    let mut alerts = Vec::new();
    for item in entries(&sources["alerts"]["body"]).iter().take(10) {
        let id = item["product_id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("alert-{now}"));
        let mut a = json!({"id":id,"message":item["message"].as_str().unwrap_or_default().chars().take(200).collect::<String>()});
        copied(&mut a, item, &[("issue_datetime", "issue_datetime")]);
        alerts.push(a);
    }
    let mut flares = Vec::new();
    for item in entries(&sources["flares"]["body"]).iter().take(5) {
        if item["max_class"].as_str().is_none_or(str::is_empty) {
            continue;
        }
        let mut row = json!({});
        copied(
            &mut row,
            item,
            &[
                ("class", "max_class"),
                ("begin", "begin_time"),
                ("peak", "max_time"),
                ("end", "end_time"),
            ],
        );
        flares.push(row);
    }
    let when = kp
        .and_then(|_| latest["time_tag"].as_str())
        .unwrap_or_default();
    reply(
        200,
        None,
        json!({"kp_index":kp,"kp_available":kp.is_some(),"storm_level":level,"storm_color":colour,
       "kp_timestamp":when,"alerts":alerts,"solar_flares":flares,"timestamp":timestamp(now)}),
    )
}
fn rain_body(input: &V) -> Option<V> {
    if !valid(input) {
        return None;
    }
    let body = &input["body"];
    let host = body["host"].as_str()?.strip_prefix("https://")?;
    let frames: Vec<_> = entries(&body["radar"]["past"])
        .iter()
        .filter_map(|f| {
            let path = f["path"].as_str()?;
            let lower = path.to_ascii_lowercase();
            let id = lower.strip_prefix("/v2/radar/")?;
            if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return None;
            }
            let t = f["time"].as_f64()? * 1000.;
            Some(json!({"time":t,"path":path}))
        })
        .collect();
    (!frames.is_empty()).then(|| json!({"host":format!("https://{host}"),"frames":frames}))
}

#[derive(Default)]
pub struct Routes {
    weather: weather::Weather,
    rain: Option<(u64, V)>,
}
impl Routes {
    pub fn weather_stale(&self) -> bool {
        self.weather.stale
    }
    pub fn rain_fresh(&self, now: u64) -> bool {
        self.rain.as_ref().is_some_and(|(until, _)| *until >= now)
    }
    pub fn get(&mut self, path: &str, sources: &V, now: u64, uptime: u64) -> V {
        match path {
            "weather" => self.weather.get(sources, now),
            "health" => health(now, uptime),
            "earthquakes" => earthquakes(&sources["main"], now),
            "radar" => outages(&sources["main"], now),
            "space-weather" => solar(sources, now),
            "rain" => {
                if !self.rain_fresh(now) {
                    if let Some(body) = rain_body(&sources["main"]) {
                        self.rain = Some((now.saturating_add(120000), body))
                    }
                }
                match &self.rain {
                    None => reply(502, None, json!({"error":"Rain radar unavailable"})),
                    Some((_, v)) => reply(200, Some("public, max-age=60"), v.clone()),
                }
            }
            _ => reply(404, None, json!({"error":"Unknown route"})),
        }
    }
}
