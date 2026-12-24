//! Same-origin still images for the original camera viewer and analysis worker.
use super::{Catalog, Query, images::Pictures, now, timestamp};
use osiris_supervisor::frames::{allowed, lookup, mime};
use serde_json::json;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        mpsc::{SyncSender, TrySendError, sync_channel},
    },
    time::{Duration, Instant},
};
use tiny_http::{Header, Request, Response};

fn fail(req: Request, status: u16, reason: &str) {
    let _ = req.respond(
        Response::from_data(json!({"error":reason}).to_string().into_bytes())
            .with_status_code(status)
            .with_header(Header::from_bytes("Content-Type", super::JSON).unwrap())
            .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
            .with_header(Header::from_bytes("X-Content-Type-Options", "nosniff").unwrap())
            .with_header(
                Header::from_bytes(
                    "Content-Security-Policy",
                    "default-src 'none'; frame-ancestors 'none'",
                )
                .unwrap(),
            ),
    );
}
struct Frame {
    key: String,
    at: Instant,
    stamp: String,
    data: Vec<u8>,
    kind: &'static str,
}
impl Frame {
    fn respond(&self, req: Request) {
        let mut response = Response::from_data(self.data.clone());
        for (key, value) in [
            ("Content-Type", self.kind),
            ("X-Frame-At", &self.stamp),
            ("Cache-Control", "private, max-age=4"),
            ("Cross-Origin-Resource-Policy", "same-origin"),
            ("X-Content-Type-Options", "nosniff"),
            (
                "Content-Security-Policy",
                "default-src 'none'; frame-ancestors 'none'",
            ),
        ] {
            response.add_header(Header::from_bytes(key, value).unwrap());
        }
        let _ = req.respond(response);
    }
}
#[derive(Default)]
struct Limits {
    recent: VecDeque<Instant>,
}
impl Limits {
    fn admit(&mut self, at: Instant) -> bool {
        while self
            .recent
            .front()
            .is_some_and(|v| at.duration_since(*v) >= Duration::from_secs(60))
        {
            self.recent.pop_front();
        }
        if self.recent.len() >= 90 {
            return false;
        }
        self.recent.push_back(at);
        true
    }
}
fn fetch(agent: &ureq::Agent, pictures: &Pictures, key: String) -> Result<Frame, &'static str> {
    let url = if let Some((source, q)) = lookup(&key) {
        let query: Query = form_urlencoded::parse(q.as_bytes()).into_owned().collect();
        let (status, kind, url) = pictures.route(source, &query);
        if status != 302 || kind == "fallback" {
            return Err("The camera has no current picture");
        }
        url
    } else {
        key.clone()
    };
    if !allowed(&url) {
        return Err("Unsupported frame publisher");
    }
    let mut r = agent
        .get(&url)
        .header(
            "User-Agent",
            "Osiris-RS/0.1 (https://github.com/Heramb04/osiris-rs)",
        )
        .header("Accept", "image/jpeg,image/png,image/gif,image/webp")
        .call()
        .map_err(|_| "The camera could not be reached")?;
    if !r.status().is_success() {
        return Err("The camera did not return a picture");
    }
    let data = r
        .body_mut()
        .with_config()
        .limit(4_000_000)
        .read_to_vec()
        .map_err(|_| "The camera sent an incomplete or oversized response")?;
    let kind = mime(&data).ok_or("The camera did not send a picture")?;
    Ok(Frame {
        key,
        at: Instant::now(),
        stamp: timestamp(now()),
        data,
        kind,
    })
}

type Job = (Instant, String, Request);
pub struct Service {
    tx: SyncSender<Job>,
    limit: Mutex<Limits>,
}
impl Service {
    pub fn new(pictures: Arc<Pictures>) -> Self {
        let (tx, rx) = sync_channel::<Job>(8);
        std::thread::spawn(move || {
            let mut cache = VecDeque::<Frame>::new();
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .https_only(true)
                .timeout_global(Some(Duration::from_secs(8)))
                .max_redirects(0)
                .build()
                .into();
            loop {
                let job = rx.recv_timeout(Duration::from_secs(4));
                cache.retain(|item| item.at.elapsed() < Duration::from_secs(4));
                let (start, key, req) = match job {
                    Ok(job) => job,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => break,
                };
                if let Some(hit) = cache.iter().find(|f| f.key == key) {
                    hit.respond(req);
                    continue;
                }
                if start.elapsed() > Duration::from_secs(8) {
                    fail(req, 503, "Frame queue busy");
                    continue;
                }
                match fetch(&agent, &pictures, key) {
                    Err(message) => fail(req, 502, message),
                    Ok(frame) => {
                        frame.respond(req);
                        let mut used =
                            cache.iter().map(|v| v.data.len()).sum::<usize>() + frame.data.len();
                        while used > 12_000_000 || cache.len() >= 90 {
                            if let Some(old) = cache.pop_front() {
                                used -= old.data.len()
                            } else {
                                break;
                            }
                        }
                        cache.push_back(frame);
                    }
                }
            }
        });
        Self {
            tx,
            limit: Mutex::default(),
        }
    }
}
pub fn dispatch(service: Option<&Service>, catalog: Option<&Catalog>, proxy: bool, req: Request) {
    let (Some(service), Some(catalog)) = (service, catalog) else {
        return fail(req, 503, "Select a catalogue and enable picture lookups");
    };
    let query = req.url().split_once('?').map_or("", |(_, s)| s);
    let field = if proxy { "url" } else { "id" };
    let Some((_, value)) = form_urlencoded::parse(query.as_bytes()).find(|(k, _)| k == field)
    else {
        return fail(req, 400, "Missing camera parameter");
    };
    let value = value.trim();
    if value.is_empty() || (!proxy && value.len() > 200) {
        return fail(req, 400, "Invalid camera parameter");
    }
    let key = if proxy {
        if !catalog.has_proxy(value) {
            return fail(req, 404, "Unknown catalogue picture");
        }
        value.to_owned()
    } else {
        match catalog.still(value) {
            None => return fail(req, 404, "No camera with that id"),
            Some(None) => return fail(req, 422, "Camera has no still frame"),
            Some(Some(v)) => v,
        }
    };
    if !allowed(&key) && lookup(&key).is_none() {
        return fail(req, 422, "Unsupported frame publisher");
    }
    let at = Instant::now();
    if !service.limit.lock().unwrap().admit(at) {
        return fail(req, 429, "Too many frames in a minute. Wait a moment.");
    }
    if let Err(TrySendError::Full((_, _, r)) | TrySendError::Disconnected((_, _, r))) =
        service.tx.try_send((at, key, req))
    {
        fail(r, 503, "Frame queue busy")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_rate_boundary() {
        let mut gate = Limits::default();
        let now = Instant::now();
        for _ in 0..90 {
            assert!(gate.admit(now))
        }
        assert!(!gate.admit(now + Duration::from_secs(59)));
        assert!(gate.admit(now + Duration::from_secs(60)));
    }
}
