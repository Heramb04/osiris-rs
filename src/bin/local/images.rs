//! On-demand, bounded lookups for camera publishers with rotating image links.
use super::{JSON, Output, Query, error, now};
use osiris_supervisor::pictures::{self, Index, Source};
use serde_json::{Value as V, json};
use std::{collections::HashMap, sync::Mutex, time::Duration};

struct Entry {
    next: u64,
    valid_at: u64,
    data: Index,
    failed: bool,
}
#[derive(Default)]
struct Cache {
    entries: HashMap<String, Entry>,
}
impl Cache {
    fn resolve(
        &mut self,
        provider: &str,
        id: &str,
        at: u64,
        source: Source,
        read: impl FnOnce(&str) -> Option<V>,
    ) -> V {
        let key = source.url;
        if self.entries.get(&key).is_none_or(|entry| entry.next <= at) {
            let result = read(&key).and_then(|body| pictures::parse(provider, id, &body, at));
            if self.entries.len() >= 128 && !self.entries.contains_key(&key) {
                if let Some(old) = self
                    .entries
                    .iter()
                    .min_by_key(|(_, v)| v.next)
                    .map(|(k, _)| k.clone())
                {
                    self.entries.remove(&old);
                }
            }
            if let Some(data) = result {
                let bytes: usize = self.entries.values().map(|e| e.data.bytes()).sum();
                if bytes + data.bytes() > 12 * 1024 * 1024 {
                    self.entries.clear()
                }
                if data.bytes() > 12 * 1024 * 1024 {
                    return json!({"status":502,"error":"Provider returned too much data"});
                }
                self.entries.insert(
                    key.clone(),
                    Entry {
                        next: at + source.refresh,
                        valid_at: at,
                        data,
                        failed: false,
                    },
                );
            } else {
                let current = self.entries.entry(key.clone()).or_insert_with(|| Entry {
                    next: 0,
                    valid_at: 0,
                    data: Index::default(),
                    failed: true,
                });
                current.next = at + source.retry;
                current.failed = true;
            }
        }
        let hit = &self.entries[&key];
        let mut reply = pictures::response(provider, id, at, Some(&hit.data));
        if hit.failed {
            if reply["status"] == 404 || at.saturating_sub(hit.valid_at) > 10_800_000 {
                return json!({"status":502,"error":"Camera provider unavailable"});
            }
            reply["fallback"] = json!(true);
        }
        reply
    }
}
pub struct Pictures {
    cache: Mutex<Cache>,
    agent: ureq::Agent,
    last: Mutex<HashMap<String, V>>,
}
impl Pictures {
    pub fn new() -> Self {
        Self {
            cache: Mutex::default(),
            last: Mutex::default(),
            agent: ureq::Agent::config_builder()
                .https_only(true)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(15)))
                .build()
                .into(),
        }
    }
    fn fetch(&self, provider: &str, url: &str) -> Option<V> {
        let mut r = self
            .agent
            .get(url)
            .header(
                "User-Agent",
                "Osiris-RS/0.1 (https://github.com/Heramb04/osiris-rs)",
            )
            .call()
            .ok()?;
        if !r.status().is_success() {
            return None;
        }
        let bytes = r
            .body_mut()
            .with_config()
            .limit(6 * 1024 * 1024)
            .read_to_vec()
            .ok()?;
        match provider {
            "estonia" | "singapore" => serde_json::from_slice(&bytes).ok(),
            _ => String::from_utf8(bytes).ok().map(V::String),
        }
    }
    pub fn report(&self) -> V {
        let records = self.last.lock().unwrap();
        let checks: Vec<_> = pictures::NAMES
            .iter()
            .map(|id| {
                records
                    .get(*id)
                    .cloned()
                    .unwrap_or_else(|| json!({"name":id,"state":"unchecked"}))
            })
            .collect();
        json!({"scope":"link resolution only","checks":checks})
    }
    pub fn route(&self, name: &str, q: &Query) -> Output {
        let key = if name == "andorra" { "img" } else { "id" };
        let id = q.get(key).map(String::as_str).unwrap_or("");
        let msg = if let Some(source) = pictures::source(name, id) {
            let Ok(mut cache) = self.cache.try_lock() else {
                return error(503, "Picture lookup busy. Retry shortly.");
            };
            cache.resolve(name, id, now(), source, |url| self.fetch(name, url))
        } else {
            pictures::response(name, id, now(), None)
        };
        if pictures::source(name, id).is_some() || msg["status"] == 302 {
            let state = if msg["fallback"] == true {
                "stale"
            } else if msg["status"] == 302 {
                "resolved"
            } else if msg["status"] == 404 {
                "missing"
            } else {
                "down"
            };
            let mut last = self.last.lock().unwrap();
            let at = now();
            let good = if state == "resolved" {
                json!(at)
            } else {
                last.get(name)
                    .map(|row| row["good"].clone())
                    .unwrap_or(V::Null)
            };
            last.insert(
                name.into(),
                json!({"name":name,"state":state,"at":at,"good":good}),
            );
        }
        if let Some(url) = msg["location"].as_str() {
            return (
                302,
                if msg["fallback"] == true {
                    "fallback"
                } else {
                    JSON
                },
                url.to_owned(),
            );
        }
        error(
            msg["status"].as_u64().unwrap_or(502) as u16,
            msg["error"].as_str().unwrap_or("No picture"),
        )
    }
}

pub fn picture_route(v: &V) -> Option<String> {
    for key in ["feed_url", "stream_url"] {
        let Some(path) = v[key].as_str().and_then(|s| s.strip_prefix("/api/cctv/")) else {
            continue;
        };
        let Some((name, query)) = path.split_once('?') else {
            continue;
        };
        let Some((field, id)) = query.split_once('=') else {
            continue;
        };
        if (name == "andorra"
            && field == "img"
            && pictures::response(name, id, 0, None)["status"] == 302)
            || (field == "id" && pictures::source(name, id).is_some())
        {
            return Some(format!("/api/cctv/{path}"));
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_links_expire_even_during_repeated_failures() {
        let mut cache = Cache::default();
        let provider = "estonia";
        let resolve = |cache: &mut Cache, id: &str, at: u64, read: fn(&str) -> Option<V>| {
            cache.resolve(
                provider,
                id,
                at,
                pictures::source(provider, id).unwrap(),
                read,
            )
        };
        let first = resolve(&mut cache, "12", 100, |_| {
            Some(
                json!({"features":[{"geometry":{"x":24,"y":58},"attributes":{"image_path":"12/12_202701010000.jpg","image_time":100}}]}),
            )
        });
        assert_eq!(first["status"], 302);
        assert_eq!(
            resolve(&mut cache, "13", 200, |_| unreachable!())["status"],
            404
        );
        assert_eq!(resolve(&mut cache, "12", 60100, |_| None)["fallback"], true);
        assert_eq!(resolve(&mut cache, "12", 10800101, |_| None)["status"], 502);
    }
    #[test]
    fn catalog_links_are_fixed_local_paths() {
        for path in [
            "https://example.invalid",
            "/api/cctv/chile?id=123&more",
            "/api/cctv/andorra?img=../a.gif",
            "/api/cctv/estonia?id=\n",
        ] {
            assert!(picture_route(&json!({"feed_url":path})).is_none());
        }
        assert!(picture_route(&json!({"stream_url":"/api/cctv/andorra?img=cam.gif"})).is_some());
    }
}
