//! Normalize public weather alerts. Preserve the original source order and cache rules.
use super::{V, copied, entries, json, reply, timestamp, valid};

fn string<'a>(v: &'a V, default: &'a str) -> &'a str {
    v.as_str().filter(|s| !s.is_empty()).unwrap_or(default)
}
fn point(c: &V) -> Option<(f64, f64)> {
    let (x, y) = (c[0].as_f64()?, c[1].as_f64()?);
    (x.abs() <= 180. && y.abs() <= 90.).then_some((x, y))
}
fn center(g: &V) -> Option<(f64, f64)> {
    let c = &g["coordinates"];
    let ring = match g["type"].as_str()? {
        "Point" => return point(c),
        "Polygon" => entries(&c[0]),
        "MultiPolygon" => entries(&c[0][0]),
        _ => return None,
    };
    if ring.is_empty() {
        return None;
    }
    let (mut x, mut y) = (0., 0.);
    for pair in ring {
        let (a, b) = point(pair)?;
        x += a;
        y += b;
    }
    Some((x / ring.len() as f64, y / ring.len() as f64))
}
fn nasa(event: &V) -> Option<V> {
    let g = entries(&event["geometry"]).last()?;
    if g["type"] != "Point" {
        return None;
    }
    let (x, y) = point(&g["coordinates"])?;
    let c = &event["categories"][0];
    let category = string(&c["id"], "unknown");
    let (kind, icon, level) = match category {
        "earthquakes" | "wildfires" => return None,
        "severeStorms" => ("Severe Storm", "cyclone", "high"),
        "volcanoes" => ("Volcano Eruption", "volcano", "high"),
        "seaIce" => ("Iceberg / Sea Ice", "ice", "medium"),
        _ => (string(&c["title"], "Anomaly"), "alert", "low"),
    };
    let mut v = json!({"id":format!("eonet-{}",string(&event["id"],"undefined")),"category":category,
        "type":kind,"icon":icon,"severity":level,"lat":y,"lng":x,
        "source":string(&event["sources"][0]["url"],"NASA EONET"),"provider":"NASA EONET"});
    copied(&mut v, event, &[("title", "title")]);
    copied(&mut v, g, &[("date", "date")]);
    Some(v)
}

fn nws(feature: &V) -> Option<V> {
    let (x, y) = center(&feature["geometry"])?;
    let p = &feature["properties"];
    let id = string(&p["id"], string(&p["@id"], string(&p["event"], "")));
    let level = match p["severity"].as_str() {
        Some("Extreme" | "Severe") => "high",
        Some("Moderate") => "medium",
        _ => "low",
    };
    let mut v = json!({"id":if id.is_empty(){format!("nws-{y}")}else{format!("nws-{id}")},
        "title":string(&p["headline"],string(&p["event"],"NWS Weather Alert")),
        "category":"weatherAlerts","type":string(&p["event"],"Weather Alert"),
        "icon":"weather","severity":level,"lat":y,"lng":x,
        "source":string(&p["@id"],"https://api.weather.gov/alerts/active"),"provider":"NOAA/NWS"});
    copied(
        &mut v,
        p,
        &[
            (
                "date",
                if string(&p["effective"], "").is_empty() {
                    "sent"
                } else {
                    "effective"
                },
            ),
            ("expires", "expires"),
            ("area", "areaDesc"),
            ("levelText", "severity"),
            ("urgency", "urgency"),
            ("certainty", "certainty"),
            ("issuer", "senderName"),
        ],
    );
    Some(v)
}

// Read only the simple GDACS element text consumed by the reference.
// Do not expand document types, external entities, includes or nested markup.
fn gdacs(item: &str, lower: &str) -> Option<V> {
    let tag = |name: &str| -> &str {
        let Some(start) = lower.find(&format!("<{name}")) else {
            return "";
        };
        let Some(open) = lower[start..].find('>') else {
            return "";
        };
        let begin = start + open + 1;
        let Some(end) = lower[begin..].find(&format!("</{name}>")) else {
            return "";
        };
        item[begin..begin + end].trim()
    };
    let event = tag("gdacs:eventtype");
    let (kind, icon) = match event {
        "TC" => ("Tropical Cyclone", "cyclone"),
        "FL" => ("Flood", "flood"),
        "DR" => ("Drought", "drought"),
        _ => return None,
    };
    let lat = tag("geo:lat").parse::<f64>().ok()?;
    let lng = tag("geo:long").parse::<f64>().ok()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) {
        return None;
    }
    let alert = tag("gdacs:alertlevel");
    let severity = match alert.to_ascii_lowercase().as_str() {
        "red" => "high",
        "orange" => "medium",
        _ => "low",
    };
    let link = tag("link").replace("&amp;", "&");
    let title = tag("title")
        .replace("&amp;", "&")
        .replace("&gt;", ">")
        .replace("&lt;", "<");
    let mut v = json!({"id":format!("gdacs-{event}-{}-{}",tag("gdacs:eventid"),tag("gdacs:episodeid")),
        "title":title,"category":"gdacs","type":kind,"icon":icon,"severity":severity,
        "lat":lat,"lng":lng,"date":tag("pubdate"),"provider":"GDACS",
        "source":if link.is_empty(){"https://www.gdacs.org/"}else{&link}});
    for (k, value) in [
        ("area", tag("gdacs:country")),
        ("levelText", alert),
        ("impact", tag("gdacs:severity")),
        ("population", tag("gdacs:population")),
    ] {
        if !value.is_empty() {
            v[k] = json!(value)
        }
    }
    Some(v)
}

#[derive(Default)]
pub(super) struct Weather {
    until: u64,
    events: Vec<V>,
    pub(super) stale: bool,
}
impl Weather {
    pub(super) fn get(&mut self, s: &V, now: u64) -> V {
        if now >= self.until || self.events.is_empty() {
            let mut next = Vec::new();
            let mut any = false;
            for (key, field, parse) in [
                ("eonet", "events", nasa as fn(&V) -> Option<V>),
                ("nws", "features", nws),
            ] {
                if valid(&s[key]) && s[key]["body"][field].is_array() {
                    any = true;
                    next.extend(
                        entries(&s[key]["body"][field])
                            .iter()
                            .take(10000)
                            .filter_map(parse),
                    );
                }
            }
            if let Some(xml) = s["gdacs"]["body"].as_str().filter(|_| valid(&s["gdacs"])) {
                let lower = xml.to_ascii_lowercase();
                any |= lower.contains("<rss") || lower.contains("<item>");
                let mut cursor = 0;
                for _ in 0..5000 {
                    let Some(i) = lower[cursor..].find("<item>") else {
                        break;
                    };
                    let start = cursor + i + 6;
                    let Some(len) = lower[start..].find("</item>") else {
                        break;
                    };
                    let end = start + len;
                    cursor = end + 7;
                    if let Some(v) = gdacs(&xml[start..end], &lower[start..end]) {
                        next.push(v)
                    }
                }
            }
            self.stale = next.is_empty() && !self.events.is_empty();
            if !self.stale {
                self.events = next
            }
            self.until = now.saturating_add(if any { 180_000 } else { 60_000 });
        }
        reply(
            200,
            Some("public, s-maxage=120, stale-while-revalidate=600"),
            json!({"total":self.events.len(),"events":self.events,"timestamp":timestamp(now)}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_geometry_is_not_positioned() {
        for c in [
            json!([]),
            json!([181, 1]),
            json!([0, 91]),
            json!([1, "none"]),
        ] {
            assert!(center(&json!({"type":"Point","coordinates":c})).is_none());
        }
    }
    #[test]
    fn last_good_survives_outage() {
        let mut w = Weather::default();
        let src = json!({"nws":{"status":200,"body":{"features":[{"geometry":{"type":"Point","coordinates":[0,0]}}]}}});
        assert_eq!(w.get(&src, 0)["body"]["total"], 1);
        assert_eq!(w.get(&V::Null, 180000)["body"]["total"], 1);
        assert!(w.stale);
        w.get(&src, 240000);
        assert!(!w.stale);
    }
}
