use osiris_supervisor::catalogue::{Camera, Point};
use serde_json::{Value as V, value::RawValue};
use std::{collections::HashMap, fs::File, io::Read};
pub struct Marker {
    pub stream: Option<String>,
    pub lat: f64,
    pub lng: f64,
    pub name: String,
    pub format: &'static str,
}
pub fn read(file: &str) -> Result<Vec<Marker>, Box<dyn std::error::Error>> {
    let mut buf = String::new();
    let input = File::open(file)?;
    if !input.metadata()?.is_file() || input.take(33554433).read_to_string(&mut buf)? > 33554432 {
        return Err("Expected a local catalogue up to 32 MiB".into());
    }
    type Object<'a> = HashMap<&'a str, &'a RawValue>;
    let root: Object = serde_json::from_str(&buf)?;
    let version = root.get("version").ok_or("missing version")?.get();
    if !matches!(version, "1" | "2") {
        return Err("unknown catalogue version".into());
    }
    let lists: Object = serde_json::from_str(root.get("regions").ok_or("missing regions")?.get())?;
    let mut out = Vec::new();
    let order: Vec<&str> = serde_json::from_str(include_str!("../../../fixtures/regions.json"))?;
    for name in order {
        if version == "1"
            && matches!(
                name,
                "texas" | "florida" | "georgia" | "northcarolina" | "canada"
            )
        {
            continue;
        }
        let Some(list) = lists.get(name) else {
            continue;
        };
        let rows: Vec<&RawValue> = serde_json::from_str(list.get())?;
        if rows.len() + out.len() > 200000 {
            return Err("catalogue limit exceeded".into());
        }
        for row in rows {
            let v: V = serde_json::from_str(row.get())?;
            let Some((lat, lng)) = v["lat"].as_f64().zip(v["lng"].as_f64()) else {
                continue;
            };
            let Some(location) = Point::new(lng, lat) else {
                continue;
            };
            let has = |key: &str| v[key].as_str().is_some_and(|s| !s.is_empty());
            let format = Camera {
                id: out.len(),
                kind: v["stream_type"].as_str(),
                feed: has("feed_url"),
                stream: has("stream_url"),
                external: has("external_url"),
                location,
            }
            .format()
            .name();
            let label = v["name"]
                .as_str()
                .unwrap_or(name)
                .chars()
                .take(120)
                .collect();
            let stream = osiris_supervisor::media::preview(
                v["stream_type"].as_str(),
                v["feed_url"].as_str(),
                v["stream_url"].as_str(),
            )
            .filter(|m| m.kind == "hls" && super::playback::allowed(m.url))
            .map(|m| m.url.to_string());
            out.push(Marker {
                stream,
                lat,
                lng,
                name: label,
                format,
            })
        }
    }
    Ok(out)
}
