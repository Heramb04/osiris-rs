//! Read the user's selected snapshot once. No background downloads or writes.
use super::regions;
use osiris_supervisor::{
    catalogue::{Camera, Point},
    providers::timestamp,
};
use serde_json::{Value as V, json, value::RawValue};
use std::fmt::Write;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
};

type Fields<'a> = HashMap<&'a str, &'a RawValue>;
const LIMIT: u64 = 32 * 1024 * 1024;
const REGIONS: &str = include_str!("../../../fixtures/regions.json");
struct Row {
    raw: Box<RawValue>,
    id: String,
    source: String,
    label: String,
    format: &'static str,
    position: Option<(f64, f64)>,
}
pub struct Catalog {
    proxies: HashSet<String>,
    order: Vec<&'static str>,
    date: String,
    by_region: HashMap<&'static str, Vec<Row>>,
    pub observation: V,
}
pub type Query = HashMap<String, String>;
fn projection(v: &V, raw: &RawValue) -> Row {
    let string = |k: &str| v[k].as_str().unwrap_or("");
    let pos = v["lng"].as_f64().zip(v["lat"].as_f64());
    let media = Camera {
        id: 0,
        kind: v["stream_type"].as_str(),
        feed: !string("feed_url").is_empty(),
        stream: !string("stream_url").is_empty(),
        external: !string("external_url").is_empty(),
        location: Point::new(0., 0.).unwrap(),
    };
    let id = match v.get("id") {
        Some(V::String(s)) => s.clone(),
        Some(x) => x.to_string(),
        None => "undefined".into(),
    };
    Row {
        raw: raw.to_owned(),
        id,
        source: v["source"].as_str().unwrap_or("undefined").into(),
        format: media.format().name(),
        label: ["name", "city", "country", "source"]
            .map(string)
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · "),
        position: pos,
    }
}
fn bbox(s: &str) -> Option<[f64; 4]> {
    let nums: Vec<f64> = s
        .split(',')
        .map(|s| s.trim().parse().ok())
        .collect::<Option<_>>()?;
    let [w, s, e, n] = nums.try_into().ok()?;
    (w >= -180. && e <= 180. && s >= -85. && n <= 85. && w < e && s < n).then_some([w, s, e, n])
}
impl Catalog {
    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let f = File::open(path)?;
        if !f.metadata()?.is_file() {
            return Err("expected a regular file".into());
        }
        let mut buf = String::new();
        if f.take(LIMIT + 1).read_to_string(&mut buf)? as u64 > LIMIT {
            return Err("catalogue exceeds 32 MiB".into());
        }
        let root: Fields = serde_json::from_str(&buf)?;
        let version = root.get("version").ok_or("missing version")?.get();
        if !matches!(version, "1" | "2") {
            return Err("unknown catalogue version".into());
        }
        let at = root.get("builtAt").ok_or("missing date")?.get().parse()?;
        let all: Fields =
            serde_json::from_str(root.get("regions").ok_or("missing regions")?.get())?;
        let order: Vec<&'static str> = serde_json::from_str(REGIONS)?;
        let mut proxies = HashSet::new();
        let mut by_region = HashMap::new();
        let mut count = 0;
        for &name in &order {
            if version == "1"
                && matches!(
                    name,
                    "texas" | "florida" | "georgia" | "northcarolina" | "canada"
                )
            {
                continue;
            }
            let Some(list) = all.get(name) else { continue };
            let items: Vec<&RawValue> = serde_json::from_str(list.get())?;
            count += items.len();
            if count > 200_000 {
                return Err("too many entries".into());
            }
            let mut rows = Vec::with_capacity(items.len());
            for item in items {
                let v: V = serde_json::from_str(item.get())?;
                if !v.is_object() {
                    return Err("invalid camera entry".into());
                }
                if v["feed_url"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("/api/cctv/proxy?"))
                {
                    if let Some(url) = osiris_supervisor::frames::still(&v) {
                        if osiris_supervisor::frames::allowed(&url) {
                            proxies.insert(url);
                        }
                    }
                }
                rows.push(projection(&v, item));
            }
            by_region.insert(name, rows);
        }
        let pending: Vec<_> = order
            .iter()
            .filter(|k| !by_region.contains_key(**k))
            .collect();
        let observation = json!({"count":count,"regions":order.len(),"pending":pending});
        Ok(Self {
            proxies,
            order,
            date: timestamp(at),
            by_region,
            observation,
        })
    }
    pub fn has_proxy(&self, url: &str) -> bool {
        self.proxies.contains(url)
    }
    pub fn still(&self, id: &str) -> Option<Option<String>> {
        let row = self
            .order
            .iter()
            .filter_map(|name| self.by_region.get(name))
            .flatten()
            .find(|row| row.id == id)?;
        let v: V = serde_json::from_str(row.raw.get()).ok()?;
        Some(osiris_supervisor::frames::still(&v))
    }
    pub fn api(&self, q: &Query) -> (u16, String) {
        let bounds=match q.get("bbox"){
            Some(value)=>match bbox(value){Some(b)=>Some(b),None=>return (400,json!({"cameras":[],"total":0,"error":"bbox is west,south,east,north in degrees"}).to_string())},None=>None
        };
        let coord = |key: &str| q.get(key).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.);
        let (lat, lng) = (coord("lat"), coord("lng"));
        let selected = match q.get("region").map(String::as_str) {
            _ if bounds.is_some() => self.order.clone(),
            Some("all") => self.order.clone(),
            Some(s) if !s.is_empty() => {
                let mut used = HashSet::new();
                s.split(',')
                    .filter(|r| self.order.contains(r) && used.insert(*r))
                    .collect()
            }
            _ if lat != 0. || lng != 0. => regions::near(lat, lng),
            _ => self.order.clone(),
        };
        let pending: Vec<_> = selected
            .iter()
            .filter(|r| !self.by_region.contains_key(**r))
            .collect();
        let mut body = json!({"timestamp":self.date,"pendingRegions":pending});
        if bounds.is_none() {
            body["regions"] = json!(selected)
        }
        if bounds.is_none() && selected == self.order && q.get("summary").is_some_and(|s| s == "1")
        {
            body["total"] = self.observation["count"].clone();
            return (200, body.to_string());
        }
        let mut out = String::from("{\"cameras\":[");
        let mut seen = HashSet::new();
        let mut sources = HashMap::new();
        let mut total = 0;
        for name in selected {
            let Some(rows) = self.by_region.get(name) else {
                continue;
            };
            for row in rows {
                if let Some([w, s, e, n]) = bounds {
                    let Some((x, y)) = row.position else { continue };
                    if x < w || x > e || y < s || y > n || !seen.insert(&row.id) {
                        continue;
                    }
                }
                if total > 0 {
                    out.push(',')
                }
                out.push_str(row.raw.get());
                total += 1;
                *sources.entry(&row.source).or_insert(0usize) += 1;
            }
        }
        body["total"] = json!(total);
        if bounds.is_none() {
            body["sources"] = json!(sources)
        }
        out.push_str("],");
        out.push_str(&body.to_string()[1..]);
        (200, out)
    }
    pub fn browse(&self, q: &Query, out: &mut String, pictures: bool) {
        let needle = q.get("q").map(|x| x.to_lowercase()).unwrap_or_default();
        let kind = q.get("format").map(String::as_str).unwrap_or("");
        let page = q
            .get("page")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0)
            .min(4000);
        let _ = write!(
            out,
            "<p>Saved {} · Catalogue only</p><form><input aria-label='Camera name or city' name=q placeholder='Name, city or source' value=\"{}\"><select name=format aria-label=Format>",
            self.date,
            super::escape(&needle)
        );
        for (id, title) in [
            ("", "All formats"),
            ("live", "HLS + MJPEG"),
            ("hls", "HLS"),
            ("mjpeg", "MJPEG"),
            ("mp4", "MP4"),
            ("jpg", "JPG stills"),
            ("iframe", "Embedded"),
        ] {
            let _ = write!(
                out,
                "<option value='{id}' {}>{title}</option>",
                if kind == id { "selected" } else { "" }
            );
        }
        out.push_str("</select><button>Filter</button></form><ol>");
        let mut count = 0;
        for row in self
            .order
            .iter()
            .filter_map(|key| self.by_region.get(key))
            .flatten()
        {
            if !(kind.is_empty()
                || row.format == kind
                || kind == "live" && matches!(row.format, "hls" | "mjpeg"))
            {
                continue;
            }
            if !needle.is_empty() && !row.label.to_lowercase().contains(&needle) {
                continue;
            }
            if (page * 50..page * 50 + 50).contains(&count) {
                let _ = write!(
                    out,
                    "<li><b>{}</b> {}",
                    row.format.to_uppercase(),
                    super::escape(&row.label)
                );
                if pictures {
                    if let Ok(v) = serde_json::from_str::<V>(row.raw.get()) {
                        if let Some(path) = super::images::picture_route(&v) {
                            let mut link = form_urlencoded::Serializer::new(String::new());
                            for (k, v) in q {
                                if matches!(k.as_str(), "format" | "q" | "page") {
                                    link.append_pair(k, v);
                                }
                            }
                            link.append_pair("picture", &path);
                            let _ = write!(
                                out,
                                " · <a href='?{}#cameras'>View picture</a>",
                                super::escape(&link.finish())
                            );
                        }
                    }
                }
                out.push_str("</li>");
            }
            count += 1;
        }
        let _ = write!(out, "</ol><p>{count} matches · Page {} ", page + 1);
        for (n, name) in [
            (page.checked_sub(1), "Previous"),
            ((page * 50 + 50 < count).then_some(page + 1), "Next"),
        ] {
            if let Some(n) = n {
                let query = form_urlencoded::Serializer::new(String::new())
                    .append_pair("q", &needle)
                    .append_pair("format", kind)
                    .append_pair("page", &n.to_string())
                    .finish();
                let _ = write!(out, "<a href=\"?{}\">{name}</a> ", super::escape(&query));
            }
        }
        out.push_str("</p>");
    }
}
