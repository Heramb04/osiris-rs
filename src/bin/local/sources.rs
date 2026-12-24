//! A single bounded camera worker keeps slow publishers off the HTTP threads.
use super::{Query, now};
use osiris_supervisor::camera_sources::{Answer, Source};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        mpsc::{SyncSender, TrySendError, sync_channel},
    },
    time::{Duration, Instant},
};
use tiny_http::{Header, Request, Response};

const MAX_BYTES: usize = 12 * 1024 * 1024;
#[derive(Default)]
struct Cache {
    entries: VecDeque<(Source, u64, Answer)>,
    bytes: usize,
}
fn size(answer: &Answer) -> usize {
    match answer {
        Answer::Jpeg(bytes) => bytes.len(),
        Answer::Redirect(url) => url.len(),
        _ => 0,
    }
}
impl Cache {
    fn get(&mut self, source: &Source, at: u64) -> Option<Answer> {
        self.entries
            .iter()
            .rev()
            .find(|(key, until, _)| key == source && at < *until)
            .map(|(_, _, v)| v.clone())
    }
    fn store(&mut self, key: Source, at: u64, data: Answer) {
        let n = size(&data);
        if n > MAX_BYTES {
            return;
        }
        while self.bytes + n > MAX_BYTES || self.entries.len() >= 300 {
            if let Some((_, _, old)) = self.entries.pop_front() {
                self.bytes -= size(&old)
            }
        }
        self.bytes += n;
        self.entries
            .push_back((key.clone(), at.saturating_add(key.ttl_ms(&data)), data));
    }
}
fn read(agent: &ureq::Agent, source: &Source) -> Result<Answer, ureq::Error> {
    let (url, post) = source.request();
    let ua = "Osiris-RS/0.1 (https://github.com/Heramb04/osiris-rs)";
    let mut response = match post {
        Some((mime, body)) => agent
            .post(&url)
            .header("User-Agent", ua)
            .header("Content-Type", mime)
            .header("Accept", "application/json")
            .send(body.as_bytes())?,
        None => agent.get(&url).header("User-Agent", ua).call()?,
    };
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Ok(source.answer(status, ""));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(8_100_000)
        .read_to_vec()?;
    Ok(source.answer(status, std::str::from_utf8(&bytes).unwrap_or("")))
}
fn respond(request: Request, answer: Answer) {
    let (code, mime, bytes, location) = match answer {
        Answer::Redirect(target) => (302, super::JSON, Vec::new(), Some(target)),
        Answer::Jpeg(bytes) => (200, "image/jpeg", bytes, None),
        Answer::Error(status) => {
            let msg = match status {
                400 => "unknown camera",
                404 => "camera unavailable",
                503 => "camera service busy or disabled",
                _ => "snapshot unavailable",
            };
            (
                status,
                super::JSON,
                json!({"error":msg}).to_string().into_bytes(),
                None,
            )
        }
    };
    let mut response = Response::from_data(bytes).with_status_code(code);
    for (key, value) in [
        ("Content-Type", mime),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Referrer-Policy", "no-referrer"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        (
            "Content-Security-Policy",
            "default-src 'none'; frame-ancestors 'none'",
        ),
    ] {
        response.add_header(Header::from_bytes(key, value).unwrap())
    }
    if let Some(url) = location {
        if let Ok(h) = Header::from_bytes("Location", url.as_bytes()) {
            response.add_header(h)
        } else {
            let _ = request.respond(Response::empty(502));
            return;
        }
    }
    let _ = request.respond(response);
}

type Job = (Source, Instant, Request);
pub struct Service {
    tx: SyncSender<Job>,
    report: Arc<Mutex<HashMap<&'static str, Value>>>,
}
impl Service {
    pub fn new() -> Self {
        let (tx, rx) = sync_channel::<Job>(8);
        let service = Self {
            tx,
            report: Arc::default(),
        };
        let report = service.report.clone();
        std::thread::spawn(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .https_only(true)
                .max_redirects(0)
                .http_status_as_error(false)
                .timeout_global(Some(Duration::from_secs(10)))
                .build()
                .into();
            let mut cache = Cache::default();
            for (source, queued, req) in rx {
                if let Some(data) = cache.get(&source, now()) {
                    respond(req, data);
                    continue;
                }
                if queued.elapsed() > Duration::from_secs(10) {
                    respond(req, Answer::Error(503));
                    continue;
                }
                let result = read(&agent, &source);
                let id = match source {
                    Source::Mississippi(..) => "ms",
                    Source::WestVirginia(..) => "wv",
                    Source::Seoul(..) => "seoul",
                    Source::Texas(..) => "texas",
                    Source::Budapest(..) => "budapest",
                };
                let state = match result {
                    Ok(Answer::Redirect(_)) => "resolved",
                    Ok(Answer::Jpeg(_)) => "picture",
                    Ok(Answer::Error(404)) => "missing",
                    _ => "down",
                };
                report
                    .lock()
                    .unwrap()
                    .insert(id, json!({"name":id,"state":state,"at":now()}));
                let answer = result.unwrap_or_else(|_| source.answer(502, ""));
                cache.store(source, now(), answer.clone());
                respond(req, answer);
            }
        });
        service
    }
    pub fn report(&self) -> Value {
        let mut records: Vec<_> = self.report.lock().unwrap().values().cloned().collect();
        records.sort_by_key(|v| v["name"].as_str().unwrap_or_default().to_owned());
        json!({"checks":records,"scope":"public agency lookups"})
    }
}
pub fn dispatch(service: Option<&Service>, kind: &str, req: Request) {
    let Some(s) = service else {
        return respond(req, Answer::Error(503));
    };
    let mut q = Query::new();
    let params = req.url().split_once('?').map_or("", |(_, q)| q);
    for (k, v) in form_urlencoded::parse(params.as_bytes()) {
        q.entry(k.into_owned()).or_insert_with(|| v.into_owned());
    }
    let Some(source) = Source::parse(kind, &q) else {
        return respond(req, Answer::Error(400));
    };
    if let Err(TrySendError::Full((_, _, request)) | TrySendError::Disconnected((_, _, request))) =
        s.tx.try_send((source, Instant::now(), req))
    {
        respond(request, Answer::Error(503))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_expiry_and_limits() {
        let mut c = Cache::default();
        let key = Source::Texas("DAL".into(), "01".into());
        c.store(key.clone(), 5, Answer::Jpeg(vec![7; 10]));
        assert!(c.get(&key, 20_004).is_some());
        assert!(c.get(&key, 20_005).is_none());
        for i in 0..350 {
            c.store(Source::Budapest(i.to_string()), 10, Answer::Error(404))
        }
        assert_eq!(c.entries.len(), 300);
        assert_eq!(c.bytes, 0);
    }
}
