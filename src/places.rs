//! Native GeoNames search. See assets/README.md for data credits.
use serde_json::{Value as V, value::RawValue};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}' | '\'' | '’' | '`'))
        .collect::<String>()
        .to_lowercase()
        .trim()
        .to_owned()
}
#[derive(Debug)]
pub struct Place {
    pub name: String,
    key: String,
    pub country: String,
    pub code: String,
    pub region: String,
    pub lat: f64,
    pub lng: f64,
    pub population: u64,
    pub capital: bool,
    pub kind: &'static str,
}
impl Place {
    pub fn label(&self) -> String {
        let mut parts = vec![self.name.as_str()];
        for s in [&self.region, &self.country] {
            if !s.is_empty() && !parts.contains(&s.as_str()) {
                parts.push(s)
            }
        }
        parts.join(", ")
    }
    fn order(&self) -> u8 {
        match self.kind {
            "country" => 0,
            "city" => 1,
            _ => 2,
        }
    }
}
pub struct Places {
    pub all: Vec<Place>,
    first_city: usize,
    names: HashMap<String, Vec<usize>>,
}
impl Places {
    pub fn load() -> Self {
        let input = include_str!("../assets/places.json");
        let data: HashMap<&str, &RawValue> =
            serde_json::from_str(input).expect("verified GeoNames data");
        let countries: HashMap<String, String> =
            serde_json::from_str(data["countries"].get()).unwrap();
        let regions: HashMap<String, String> = serde_json::from_str(data["regions"].get()).unwrap();
        let mut places = Self {
            all: Vec::with_capacity(69000),
            first_city: 0,
            names: HashMap::new(),
        };
        for group in ["areas", "places"] {
            if group == "places" {
                places.first_city = places.all.len()
            }
            let rows: Vec<&RawValue> = serde_json::from_str(data[group].get()).unwrap();
            for row in rows {
                let (name, lat, lng, code, sub, population, last): (
                    String,
                    f64,
                    f64,
                    String,
                    String,
                    u64,
                    V,
                ) = serde_json::from_str(row.get()).expect("place tuple");
                let kind = match last.as_str() {
                    Some("country") => "country",
                    Some("region") => "region",
                    _ => "city",
                };
                let country = countries.get(&code).cloned().unwrap_or_default();
                let region = match kind {
                    "region" => name.clone(),
                    "city" if !sub.is_empty() => regions
                        .get(&format!("{code}.{sub}"))
                        .cloned()
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                let key = fold(&name);
                places
                    .names
                    .entry(key.clone())
                    .or_default()
                    .push(places.all.len());
                places.all.push(Place {
                    name,
                    key,
                    lat,
                    lng,
                    region,
                    country,
                    code,
                    population,
                    capital: last == 1,
                    kind,
                });
            }
        }
        places
    }
    pub fn towns(&self) -> &[Place] {
        &self.all[self.first_city..]
    }
    pub fn search(&self, q: &str, limit: usize) -> Vec<&Place> {
        let key = fold(q);
        if key.encode_utf16().count() < 2 {
            return Vec::new();
        }
        let space = format!(" {key}");
        let hyphen = format!("-{key}");
        let mut found: Vec<_> = self
            .all
            .iter()
            .filter_map(|p| {
                let rank = if p.key == key {
                    0
                } else if p.key.starts_with(&key) {
                    1
                } else if p.key.contains(&space) || p.key.contains(&hyphen) {
                    2
                } else {
                    return None;
                };
                Some((rank, p))
            })
            .collect();
        // The original gives precedence to kind for a shared spelling.
        // Never move an unrelated prefix match across a larger population.
        found.sort_by_key(|(r, p)| (*r, std::cmp::Reverse(p.population)));
        for group in found.chunk_by_mut(|(_, a), (_, b)| a.key == b.key) {
            if group.len() > 1 {
                group.sort_by_key(|(_, p)| p.order())
            }
        }
        found.into_iter().take(limit).map(|(_, p)| p).collect()
    }
    pub fn named(&self, q: &str, cc: &[&str]) -> Vec<&Place> {
        let mut items: Vec<_> = self
            .names
            .get(&fold(q))
            .into_iter()
            .flatten()
            .map(|&i| &self.all[i])
            .filter(|p| cc.is_empty() || cc.iter().any(|s| p.code.eq_ignore_ascii_case(s)))
            .collect();
        items.sort_by_key(|p| std::cmp::Reverse(p.population));
        items
    }
    pub fn near(&self, lat: f64, lng: f64, max_km: f64) -> Option<&Place> {
        let band = max_km / 111.;
        let cos = lat.to_radians().cos();
        let mut score = f64::INFINITY;
        let mut best = None;
        for p in self.towns() {
            let dy = p.lat - lat;
            if dy.abs() > band {
                continue;
            }
            let mut dx = p.lng - lng;
            if dx > 180. {
                dx -= 360.
            } else if dx < -180. {
                dx += 360.
            }
            let km = 111.2 * dy.hypot(dx * cos);
            if km > max_km {
                continue;
            }
            let value = km / (p.population.max(1) as f64).cbrt();
            if value < score {
                score = value;
                best = Some(p)
            }
        }
        best
    }
}
