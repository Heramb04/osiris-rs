//! Original still-frame selection. Network admission is a separate check.
use serde_json::Value as V;

const LOOKUPS: [&str; 4] = ["estonia", "chile", "singapore", "japan-roads"];
pub fn lookup(feed: &str) -> Option<(&str, &str)> {
    let (name, query) = feed.strip_prefix("/api/cctv/")?.split_once('?')?;
    LOOKUPS.contains(&name).then_some((name, query))
}
pub fn still(row: &V) -> Option<String> {
    if !matches!(row["stream_type"].as_str(), None | Some("" | "jpg" | "mp4")) {
        return None;
    }
    let feed = row["feed_url"].as_str()?;
    if lookup(feed).is_some() {
        return Some(feed.into());
    }
    let value = if let Some(q) = feed.strip_prefix("/api/cctv/proxy?") {
        form_urlencoded::parse(q.as_bytes())
            .find(|(k, _)| k == "url")?
            .1
            .into_owned()
    } else {
        feed.into()
    };
    let (scheme, rest) = value.split_once("://")?;
    ((!rest.is_empty())
        && (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
        && !rest.chars().any(char::is_whitespace))
    .then_some(value)
}

pub fn mime(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [255, 216, 255, ..] => Some("image/jpeg"),
        [137, 80, 78, 71, ..] if bytes.len() >= 8 => Some("image/png"),
        _ if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        _ if bytes.starts_with(b"GIF8") => Some("image/gif"),
        _ => None,
    }
}

// Never derive a destination from an arbitrary user URL. Only exact public agency
// names, HTTPS, the standard port and a matching catalogue entry are eligible.
const PUBLISHERS: &str = include_str!("../fixtures/frame-hosts.txt");
pub fn allowed(url: &str) -> bool {
    if url.len() > 4096
        || url.contains(['#', '\\'])
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return false;
    }
    let Some((host, path)) = url.strip_prefix("https://").and_then(|v| v.split_once('/')) else {
        return false;
    };
    !path.is_empty() && PUBLISHERS.lines().any(|h| !h.is_empty() && h == host)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn require_exact_host_and_https() {
        assert!(allowed("https://fl511.com/image.jpg"));
        for value in [
            "https://fl511.com:99/image.jpg",
            "https://fl511.com@other.invalid/a",
            "http://fl511.com/x",
            "https://other.fl511.com/a",
            "https://fl511.com.invalid/a",
            "https://127.0.0.1/a",
            "https://fl511.com/x\r\n",
            "https:///x",
        ] {
            assert!(!allowed(value));
        }
    }
}
