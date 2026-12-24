//! Public agency lookups for camera IDs. Only fixed HTTPS origins are requested.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value as V, json};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Redirect(String),
    Jpeg(Vec<u8>),
    Error(u16),
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    Mississippi(String, String, bool),
    WestVirginia(String, bool),
    Seoul(String, bool),
    Texas(String, String),
    Budapest(String),
}
fn digits(s: &str, limit: usize) -> bool {
    !s.is_empty() && s.len() <= limit && s.bytes().all(|b| b.is_ascii_digit())
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn numbered(host: &str, prefix: &str, suffix: &str) -> bool {
    host.strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(suffix))
        .is_some_and(|n| digits(n, 10))
}
fn seoul(body: &str, cam: &str) -> Option<String> {
    let v: V = serde_json::from_str(body).ok()?;
    let row = v["rows"].as_array()?.iter().find(|r| {
        r["cctvId"] == cam || r["cctvId"].as_u64().is_some_and(|id| id.to_string() == cam)
    })?;
    let url = row["hlsUrl"].as_str()?.trim();
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    let allowed = numbered(host, "topiscctv", ".eseoul.go.kr")
        || numbered(
            host.strip_suffix(":443").unwrap_or(host),
            "strm",
            ".spatic.go.kr",
        );
    if !allowed
        || url.len() > 2048
        || !path.ends_with("/playlist.m3u8")
        || !path.split('/').all(|p| {
            !p.is_empty()
                && p != "."
                && p != ".."
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        })
    {
        return None;
    }
    Some(url.into())
}
fn mississippi(body: &str, cam: &str, still: bool) -> Option<String> {
    let mut first = None;
    for part in body.split("https://").skip(1) {
        let Some((host, rest)) = part.split_once("/thumbnail?application=") else {
            continue;
        };
        let Some(suffix) = host
            .strip_prefix("streaming")
            .and_then(|v| v.strip_suffix(".mdottraffic.com"))
        else {
            continue;
        };
        if suffix.len() > 48
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            continue;
        }
        let Some((app, rest)) = rest.split_once('&') else {
            continue;
        };
        let Some((id, _)) = rest
            .strip_prefix("amp;")
            .unwrap_or(rest)
            .strip_prefix("streamname=")
            .and_then(|v| v.split_once(".stream"))
        else {
            continue;
        };
        if !name(app) || !name(id) {
            continue;
        }
        let target = if still {
            format!(
                "https://{host}/thumbnail?application={app}&streamname={id}.stream&size=1280x720&fitmode=letterbox&format=jpg"
            )
        } else {
            format!("https://{host}/{app}/{id}.stream/playlist.m3u8")
        };
        if id == cam {
            return Some(target);
        }
        first.get_or_insert(target);
    }
    first
}
fn west_virginia(body: &str, cam: &str) -> Option<String> {
    let target = format!("/rtplive/{cam}/playlist.m3u8");
    body.split("https://").skip(1).find_map(|s| {
        let (host, _) = s.split_once(&target)?;
        numbered(host, "vtc", ".roadsummary.com").then(|| format!("https://{host}{target}"))
    })
}
const DISTRICTS: &str = "ABL AMA ATL AUS BMT BWD BRY CHS CRP DAL ELP FTW HOU LRD LBB LFK ODA PAR PHR SJT SAT TYL WAC WFS YKM";
impl Source {
    pub fn parse(kind: &str, q: &HashMap<String, String>) -> Option<Self> {
        let get = |k: &str| q.get(k).map_or("", String::as_str);
        let (cam, site, still) = (get("cam"), get("site"), q.contains_key("still"));
        let (district, id) = (get("district"), get("id"));
        let named = cam.len() <= 32 && name(cam);
        match kind {
            "stream" => match get("src") {
                "ms" if named && digits(site, 5) => {
                    Some(Self::Mississippi(site.into(), cam.into(), still))
                }
                "wv" if named => Some(Self::WestVirginia(cam.into(), still)),
                "seoul" if digits(cam, 6) => Some(Self::Seoul(cam.into(), still)),
                _ => None,
            },
            "texas"
                if DISTRICTS.split_whitespace().any(|d| d == district)
                    && !id.trim().is_empty()
                    && id.encode_utf16().count() <= 256
                    && !id.chars().any(|c| c < ' ') =>
            {
                Some(Self::Texas(district.into(), id.into()))
            }
            "budapest" if digits(id, 6) => Some(Self::Budapest(id.into())),
            _ => None,
        }
    }
    pub fn request(&self) -> (String, Option<(&'static str, String)>) {
        match self {
            Self::Mississippi(site, ..) => (
                format!("https://www.mdottraffic.com/mapbubbles/camerasite.aspx?site={site}"),
                None,
            ),
            Self::WestVirginia(cam, ..) => (
                format!("https://www.wv511.org/flowplayeri.aspx?CAMID={cam}"),
                None,
            ),
            Self::Seoul(cam, ..) => (
                "https://topis.seoul.go.kr/map/selectCctvInfo.do".into(),
                Some((
                    "application/x-www-form-urlencoded",
                    format!("camId={cam}&cctvSourceCd=HP"),
                )),
            ),
            Self::Texas(d, id) => {
                let q = form_urlencoded::Serializer::new(String::new())
                    .append_pair("districtCode", d)
                    .append_pair("icdId", id)
                    .finish();
                (
                    format!("https://its.txdot.gov/its/DistrictIts/GetCctvSnapshotByIcdId?{q}"),
                    None,
                )
            }
            Self::Budapest(id) => (
                "https://kozutfigyelo-back.budapestkozut.hu/api/ikszr/cameraimage".into(),
                Some((
                    "application/json",
                    json!({"thumbnail":0,"externalId":id}).to_string(),
                )),
            ),
        }
    }
    pub fn ttl_ms(&self, answer: &Answer) -> u64 {
        match (self, answer) {
            (Self::Texas(..), _) => 20_000,
            (_, Answer::Redirect(_)) => 1_800_000,
            _ => 60_000,
        }
    }
    pub fn answer(&self, status: u16, body: &str) -> Answer {
        if !(200..300).contains(&status) {
            return Answer::Error(if matches!(self, Self::Texas(..)) {
                502
            } else {
                404
            });
        }
        let url = match self {
            Self::WestVirginia(cam, false) => west_virginia(body, cam),
            Self::Mississippi(_, cam, still) => mississippi(body, cam, *still),
            Self::Seoul(cam, false) => seoul(body, cam),
            Self::Texas(..) | Self::Budapest(_) => {
                let texas = matches!(self, Self::Texas(..));
                let Ok(data) = serde_json::from_str::<V>(body) else {
                    return Answer::Error(if texas { 502 } else { 404 });
                };
                let text = if texas {
                    &data["snippet"]
                } else if data["success"] == true {
                    &data["data"]["image"]
                } else {
                    &V::Null
                };
                if text.is_null() || text == "" {
                    return Answer::Error(404);
                }
                let Some(s) = text.as_str().filter(|s| s.len() <= 8_000_000) else {
                    return Answer::Error(if texas { 502 } else { 404 });
                };
                return match STANDARD.decode(s) {
                    Ok(bytes) if bytes.len() >= 4 && bytes.starts_with(&[255, 216, 255]) => {
                        Answer::Jpeg(bytes)
                    }
                    _ => Answer::Error(404),
                };
            }
            _ => None,
        };
        url.map_or(Answer::Error(404), Answer::Redirect)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_destinations_and_encoding() {
        assert_eq!(
            Source::Texas("DAL".into(), "a+b & x".into()).request().0,
            "https://its.txdot.gov/its/DistrictIts/GetCctvSnapshotByIcdId?districtCode=DAL&icdId=a%2Bb+%26+x"
        );
        assert_eq!(
            west_virginia(
                "https://vtc2.roadsummary.com.invalid/rtplive/A/playlist.m3u8",
                "A"
            ),
            None
        );
        assert_eq!(
            mississippi(
                "https://streaming.other.invalid/thumbnail?application=app&streamname=a.stream",
                "a",
                false
            ),
            None
        );
        for url in [
            "https://strm2.spatic.go.kr/../playlist.m3u8",
            "https://strm2.spatic.go.kr@invalid.test/path/playlist.m3u8",
        ] {
            assert_eq!(
                seoul(
                    &json!({"rows":[{"cctvId":"2","hlsUrl":url}]}).to_string(),
                    "2"
                ),
                None
            );
        }
    }
}
