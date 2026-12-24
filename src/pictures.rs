//! Current public camera image selection. Only provider-owned locations can be returned.
use serde_json::{Value as V, json};
use std::collections::HashMap;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const HOUR: u64 = 3600000;
pub const NAMES: [&str; 5] = ["andorra", "singapore", "estonia", "japan-roads", "chile"];
const SG: &str = "https://images.data.gov.sg/api/traffic-images/";
const CL: &str = "https://aipchile.dgac.gob.cl/camara/ftp/";
const JP: &str = "https://www.road-info-prvs.mlit.go.jp/roadinfo";
#[derive(Debug, Clone)]
pub struct Source {
    pub url: String,
    pub refresh: u64,
    pub retry: u64,
}
fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}
fn number(s: &str, n: usize) -> bool {
    s.len() <= n && !s.starts_with('0') && digits(s)
}
fn japan_id(s: &str) -> bool {
    (6..=14).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && s[..2].parse::<u8>().is_ok_and(|b| (81..=90).contains(&b))
}
pub fn source(name: &str, id: &str) -> Option<Source> {
    let (url,refresh,retry)=match name{
        "singapore" if number(id,8)=>("https://api.data.gov.sg/v1/transport/traffic-images".to_owned(),60000,60000),
        "estonia" if number(id,6)=>("https://www.tarktee.ee/tarktee/rest/services/tram/road_cameras/MapServer/0/query?where=1%3D1&outFields=site_name,image_path,image_time&outSR=4326&f=json".to_owned(),60000,60000),
        "chile" if number(id,4)=>(format!("https://aipchile.dgac.gob.cl/camara/show/id/{id}"),120000,30000),
        "japan-roads" if japan_id(id)=>(format!("{JP}/pc/pcImage_{}_1.html",&id[..2]),300000,60000),
        _=>return None,
    };
    Some(Source {
        url,
        refresh,
        retry,
    })
}
fn loop_url(file: &str, now: u64) -> Option<String> {
    let (stem, ext) = file.split_once('.')?;
    (!stem.is_empty()
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        && ext.eq_ignore_ascii_case("gif"))
    .then(|| format!("https://imgs.mobilitat.ad/prod/{file}?t={}", now / 300000))
}
#[derive(Default)]
pub struct Index(HashMap<String, (String, u64)>);
impl Index {
    pub fn get(&self, id: &str, now: u64) -> Option<&str> {
        let (url, expires) = self.0.get(id)?;
        (now <= *expires).then_some(url.as_str())
    }
    pub fn bytes(&self) -> usize {
        self.0
            .iter()
            .map(|(key, (value, _))| key.capacity() + value.capacity() + 96)
            .sum()
    }
}
fn parse_time(s: &str) -> Option<u64> {
    (OffsetDateTime::parse(s, &Rfc3339)
        .ok()?
        .unix_timestamp_nanos()
        / 1_000_000)
        .try_into()
        .ok()
}
fn path_safe(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 2048
        && s.split('/').all(|p| !matches!(p, "" | "." | ".."))
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/-_. ()".contains(&b))
}
fn coords(x: &V, y: &V, bounds: [f64; 4]) -> bool {
    let num = |v: &V| v.as_f64().or_else(|| v.as_str()?.parse().ok());
    let [w, s, e, n] = bounds;
    num(x)
        .zip(num(y))
        .is_some_and(|(x, y)| x >= w && x <= e && y >= s && y <= n)
}
fn singapore(item: &V) -> Option<(String, String, u64)> {
    let id = &item["camera_id"];
    let id = id
        .as_str()
        .map(str::to_string)
        .or_else(|| id.as_u64().map(|n| n.to_string()))?;
    let p = &item["location"];
    let path = item["image"].as_str()?.strip_prefix(SG)?;
    if !number(&id, 8)
        || !p["longitude"].is_number()
        || !p["latitude"].is_number()
        || !coords(&p["longitude"], &p["latitude"], [103.6, 1.15, 104.1, 1.48])
        || !path_safe(path)
        || !matches!(
            path.rsplit_once('.')?.1.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg"
        )
    {
        return None;
    }
    let t = parse_time(item["timestamp"].as_str()?)?;
    Some((
        id,
        format!("{SG}{}", path.replace(' ', "%20")),
        t.saturating_add(HOUR),
    ))
}
fn estonia(row: &V) -> Option<(String, String, u64)> {
    let a = &row["attributes"];
    let p = &row["geometry"];
    if !p["x"].is_number()
        || !p["y"].is_number()
        || !coords(&p["x"], &p["y"], [21.6, 57.4, 28.3, 59.9])
    {
        return None;
    }
    let path = a["image_path"].as_str()?;
    let (id, file) = path.split_once('/')?;
    let date = file
        .strip_prefix(id)?
        .strip_prefix('_')?
        .strip_suffix(".jpg")?;
    if !number(id, 6) || date.len() != 12 || !digits(date) {
        return None;
    }
    Some((
        id.into(),
        format!("https://www.tarktee.ee/images/{path}"),
        a["image_time"].as_u64()?.saturating_add(3 * HOUR),
    ))
}
fn japan(row: &V, now: u64) -> Option<(String, String, u64)> {
    let id = row["doro_gazo_joho_kanri_id"].as_str()?;
    let xy = &row["gis_point"];
    let coord = |v: &V| v.as_f64().or_else(|| v.as_str()?.parse().ok());
    let (x, y) = (coord(&xy[0])?, coord(&xy[1])?);
    if !japan_id(id) || !(x > 122. && x < 154. && y > 20. && y < 46.) {
        return None;
    }
    row["fileList"].as_array()?.iter().find_map(|shot| {
        if !(shot["kiki_jotai_cd"] == 1 || shot["kiki_jotai_cd"] == "1") {
            return None;
        }
        let (folder, file) = shot["file"].as_str()?.split_once("/s_")?;
        let (camera, ext) = file.rsplit_once('.')?;
        if folder.len() != 14 || !digits(folder) || id != camera || !matches!(ext, "jpg" | "jpeg") {
            return None;
        }
        let (date, time) = shot["get_datetime"].as_str()?.split_once(' ')?;
        let t = parse_time(&format!("{date}T{time}+09:00"))?;
        if now.saturating_sub(t) >= 3 * HOUR {
            return None;
        }
        Some((
            id.into(),
            format!("{JP}/img/doro_gazo/pc/{folder}/{file}"),
            t.saturating_add(3 * HOUR - 1),
        ))
    })
}
fn japan_page(html: &str) -> Option<V> {
    let tag = html
        .split("<input")
        .skip(1)
        .filter_map(|chunk| chunk.split_once('>'))
        .map(|(s, _)| s)
        .find(|s| s.contains("id=\"kokudoJson\""))?;
    let text = tag.split_once("value=")?.1;
    let quote = text.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    let raw = text[1..].split_once(quote)?.0;
    serde_json::from_str(
        &raw.replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&#039;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&"),
    )
    .ok()
}
fn chile(page: &str) -> Option<(String, u64)> {
    page.split("{'fecha':'")
        .skip(1)
        .filter_map(|chunk| {
            let (t, rest) = chunk.split_once("', 'imagen':'")?;
            let path = rest.split_once("'}")?.0.strip_prefix(CL)?;
            if !(9..=11).contains(&t.len())
                || !digits(t)
                || !path_safe(path)
                || !path.ends_with(".jpg")
            {
                return None;
            }
            Some((
                format!("{CL}{}", path.replace(' ', "%20")),
                t.parse::<u64>().ok()? * 1000 + 3 * HOUR - 1,
            ))
        })
        .max_by_key(|p| p.1)
}
pub fn parse(name: &str, id: &str, input: &V, now: u64) -> Option<Index> {
    let mut out = Index::default();
    let mut add = |row: Option<(String, String, u64)>| {
        if let Some((id, url, until)) = row {
            if until >= now {
                if name == "estonia" {
                    out.0.entry(id).or_insert((url, until));
                } else {
                    out.0.insert(id, (url, until));
                }
            }
        }
    };
    match name {
        "singapore" => {
            for item in input["items"][0]["cameras"].as_array()? {
                add(singapore(item))
            }
        }
        "estonia" => {
            for item in input["features"].as_array()? {
                add(estonia(item))
            }
        }
        "japan-roads" => {
            let page = japan_page(input.as_str()?)?;
            for road in page
                .as_object()?
                .values()
                .filter_map(V::as_array)
                .flatten()
                .filter_map(V::as_object)
            {
                for row in road.values() {
                    add(japan(row, now))
                }
            }
        }
        "chile" => add(chile(input.as_str()?).map(|(url, t)| (id.to_owned(), url, t))),
        _ => return None,
    }
    Some(out)
}
pub fn response(name: &str, id: &str, now: u64, index: Option<&Index>) -> V {
    let location = if name == "andorra" {
        loop_url(id, now)
    } else {
        index.and_then(|m| m.get(id, now)).map(str::to_owned)
    };
    match location {
        Some(url) => json!({"status":302,"location":url,"error":null}),
        None if name == "andorra" => json!({"status":400,"location":null,"error":"unknown camera"}),
        None => json!({"status":404,"location":null,"error":"That camera has no current picture"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn japan_skips_stale_first_picture_and_preserves_working_second() {
        let shot = |at: &str, folder: &str| json!({"file":format!("{folder}/s_81ABCD.jpg"),"kiki_jotai_cd":"1","get_datetime":at});
        let row = json!({"gis_point":[138,35],"doro_gazo_joho_kanri_id":"81ABCD","fileList":[shot("2026-01-01 00:30:00","20260101003000"),shot("2026-01-01 03:00:00","20260101030000")]});
        let now = parse_time("2026-01-01T03:30:00+09:00").unwrap();
        assert!(
            japan(&row, now)
                .unwrap()
                .1
                .ends_with("20260101030000/81ABCD.jpg")
        );
    }
    #[test]
    fn no_arbitrary_destinations() {
        for p in [
            "../a.jpg",
            "a/../../b.jpg",
            "bad%2ffile.jpg",
            "file.jpg?key",
            "file.jpg\r\n",
            "file.jpg#hash",
        ] {
            assert!(!path_safe(p));
        }
        assert!(source("japan-roads", "x€test").is_none());
        assert!(source("singapore", "1/2").is_none());
        assert!(source("chile", "34567").is_none());
    }
}
