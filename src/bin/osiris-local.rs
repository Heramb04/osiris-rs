//! Standalone, loopback-only Rust runtime. Network providers are opt-in.
#[path = "local/catalog.rs"]
mod catalog;
#[path = "local/dashboard.rs"]
mod dashboard;
#[path = "local/feeds.rs"]
mod feeds;
#[path = "local/frames.rs"]
mod frames;
#[path = "local/images.rs"]
mod images;
#[path = "local/interface.rs"]
mod interface;
#[path = "local/regions.rs"]
mod regions;
#[path = "local/sources.rs"]
mod sources;
use catalog::{Catalog, Query};
use feeds::Feeds;
use osiris_supervisor::providers::{health, timestamp};
use serde_json::{Value as V, json};
use std::{
    fmt::Write as _,
    io::Write as _,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Method, Request, Response, Server};
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
struct App {
    dashboard: dashboard::Dashboard,
    ui: Option<interface::Interface>,
    feeds: Feeds,
    sources: Option<sources::Service>,
    pictures: Option<std::sync::Arc<images::Pictures>>,
    frames: Option<frames::Service>,
    catalog: Option<Catalog>,
    start: Instant,
    port: u16,
}
fn string(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";
type Output = (u16, &'static str, String);
fn error(code: u16, text: &str) -> Output {
    (code, JSON, json!({"error":text}).to_string())
}
fn send(v: V) -> Output {
    (
        v["status"].as_u64().unwrap_or(500) as u16,
        JSON,
        v["body"].to_string(),
    )
}
impl App {
    fn page(&self, q: &Query) -> String {
        let report = self.feeds.report();
        let mut out = include_str!("local/page.html").to_owned();
        let _ = write!(
            out,
            "<strong>{}</strong> · {} UTC · <a href='/'>Refresh</a></header>",
            if self.feeds.live {
                "Public feeds enabled"
            } else if self.pictures.is_some() {
                "Camera lookups enabled"
            } else {
                "Offline"
            },
            timestamp(now()).replace('T', " ").trim_end_matches('Z')
        );
        out.push_str("<main><h2>Feed health</h2><table><thead><tr><th>Source</th><th>Status</th><th>Details</th><th>Last success (UTC)</th></tr></thead><tbody>");
        for (i, row) in report["checks"].as_array().unwrap().iter().enumerate() {
            let id = osiris_supervisor::service::FEEDS[i].0;
            let name = escape(string(&row["name"]));
            let label = if feeds::ACTIVE.contains(&id) && self.feeds.live {
                format!("<a href='/api/{id}'>{name}</a>")
            } else {
                name
            };
            let state = escape(string(&row["state"]));
            let good = row["good"]
                .as_u64()
                .map(timestamp)
                .unwrap_or_else(|| "—".into());
            let _ = write!(
                out,
                "<tr><td>{label}</td><td class='{state}'>{state}</td><td>{}</td><td>{good}</td></tr>",
                escape(string(&row["detail"]))
            );
        }
        out.push_str("</tbody></table>");
        for item in report["hosts"].as_array().unwrap() {
            let _ = write!(
                out,
                "<p class='down'>{} · {} · {}</p>",
                escape(string(&item["name"])),
                escape(string(&item["part"])),
                escape(string(&item["detail"]))
            );
        }
        out.push_str("<h2 id='cameras'>Camera directory</h2>");
        if let Some(c) = &self.catalog {
            if let Some(pictures) = &self.pictures {
                out.push_str(
                    "<p>Picture lookups enabled · Opening a picture contacts its publisher.</p>",
                );
                out.push_str("<p><a href='/api/cctv/providers'>Last picture lookups</a> · Link resolution only</p>");
                for item in pictures.report()["checks"].as_array().unwrap() {
                    if item["state"] != "unchecked" {
                        let _ = write!(
                            out,
                            "<p>{} · {} · {}</p>",
                            escape(string(&item["name"])),
                            escape(string(&item["state"])),
                            timestamp(item["at"].as_u64().unwrap_or_default())
                        );
                    }
                }
                if let Some(path) = q.get("picture") {
                    if let Some(link) = images::picture_route(&json!({"feed_url":path})) {
                        let label = if link.contains("/andorra?") {
                            "Published loop"
                        } else {
                            "Current snapshot"
                        };
                        let _ = write!(
                            out,
                            "<figure><figcaption>{label} · <a href='{}'>Check source</a></figcaption><img src='{}' alt='No current image returned' style='width:100%;max-width:850px'></figure>",
                            escape(&link),
                            escape(&link)
                        );
                    }
                }
            }
            c.browse(q, &mut out, self.pictures.is_some())
        } else {
            out.push_str(
                "<p>Select a saved catalogue with <code>--catalog FILE</code> at launch.</p>",
            )
        }
        out.push_str("</main></body></html>");
        out
    }
    fn validate(&self, req: &Request) -> Result<(), Output> {
        let mut hosts = req.headers().iter().filter(|h| h.field.equiv("Host"));
        let Some(h) = hosts.next() else {
            return Err(error(403, "Missing host"));
        };
        let host = h.value.as_str();
        if hosts.next().is_some()
            || !(host == format!("127.0.0.1:{}", self.port)
                || host == format!("localhost:{}", self.port))
        {
            return Err(error(403, "Local requests only"));
        }
        for h in req.headers() {
            if (h.field.equiv("Origin") && h.value.as_str() != format!("http://{host}"))
                || (h.field.equiv("Sec-Fetch-Site")
                    && !matches!(h.value.as_str(), "none" | "same-origin"))
            {
                return Err(error(403, "Cross-origin request refused"));
            }
        }
        if !matches!(req.method(), Method::Get | Method::Head) {
            return Err(error(405, "Read only"));
        }
        if req.url().len() > 4096 {
            return Err(error(414, "Query too long"));
        }
        Ok(())
    }
    fn route(&self, req: &Request) -> Output {
        let (path, params) = req.url().split_once('?').unwrap_or((req.url(), ""));
        let mut q = Query::new();
        for (key, val) in form_urlencoded::parse(params.as_bytes()) {
            q.entry(key.into_owned())
                .or_insert_with(|| val.into_owned());
        }
        if let Some(reply) = self.dashboard.route(
            path,
            &q,
            now(),
            self.catalog
                .as_ref()
                .and_then(|c| c.observation["count"].as_u64()),
            if path == "/api/stats" {
                self.feeds.count("weather")
            } else {
                None
            },
        ) {
            return reply;
        }
        match path {
            "/" => (200, HTML, self.page(&q)),
            "/api/health" => send(health(now(), self.start.elapsed().as_secs())),
            "/api/health/feeds" => (200, JSON, self.feeds.report().to_string()),
            "/api/cctv/sources" => match &self.sources {
                Some(service) => (200, JSON, service.report().to_string()),
                None => error(503, "Camera lookups disabled"),
            },
            "/api/cctv/providers" => match &self.pictures {
                Some(p) => (200, JSON, p.report().to_string()),
                None => error(503, "Picture lookups disabled"),
            },
            "/api/cctv" => match &self.catalog {
                None => error(503, "No saved catalogue selected"),
                Some(c) => {
                    let (code, body) = c.api(&q);
                    (code, JSON, body)
                }
            },
            _ if path
                .strip_prefix("/api/cctv/")
                .is_some_and(|s| osiris_supervisor::pictures::NAMES.contains(&s)) =>
            {
                match &self.pictures {
                    Some(pictures) => pictures.route(&path["/api/cctv/".len()..], &q),
                    None => error(
                        503,
                        "Start with --pictures to enable requests to camera publishers",
                    ),
                }
            }
            _ => match path.strip_prefix("/api/") {
                Some(id) if feeds::ACTIVE.contains(&id) => send(self.feeds.reply(id)),
                _ => error(404, "Unknown route"),
            },
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let mut port = 4317u16;
    let mut live = false;
    let mut pictures = false;
    let mut file = None;
    let mut build = None;
    let mut online = false;
    let mut args = std::env::args().skip(1);
    while let Some(key) = args.next() {
        match key.as_str() {
            "--ui" => build = Some(args.next().ok_or("missing UI build")?),
            "--online-ui" => online = true,
            "--port" => port = args.next().ok_or("missing port")?.parse()?,
            "--live" => live = true,
            "--pictures" => pictures = true,
            "--catalog" => file = Some(args.next().ok_or("missing catalogue")?),
            "-h" | "--help" => {
                println!(
                    "osiris-local [--ui BUILD [--online-ui]] [--port PORT] [--catalog FILE] [--live] [--pictures]\nOffline by default. --ui serves the original production interface. --online-ui allows its HTTPS map, media and data requests. --live contacts USGS, NOAA, RainViewer, IODA, NASA and GDACS. --pictures enables camera publishers on request."
                );
                return Ok(());
            }
            _ => return Err("unknown flag, see --help".into()),
        }
    }
    if online && build.is_none() {
        return Err("--online-ui requires --ui BUILD".into());
    }
    let ui = build
        .as_deref()
        .map(|path| interface::Interface::load(path, online))
        .transpose()?;
    let catalog = file.as_deref().map(Catalog::load).transpose()?;
    let server = Server::http(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    let port = server
        .server_addr()
        .to_ip()
        .ok_or("missing local address")?
        .port();
    let feeds = Feeds::new(live, catalog.as_ref().map(|c| &c.observation));
    let images = pictures.then(|| std::sync::Arc::new(images::Pictures::new()));
    let app = App {
        dashboard: dashboard::Dashboard::default(),
        ui,
        feeds,
        catalog,
        sources: pictures.then(sources::Service::new),
        frames: images.clone().map(frames::Service::new),
        pictures: images,
        start,
        port,
    };
    println!("LISTEN http://127.0.0.1:{port}");
    std::io::stdout().flush()?;
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| serve(&server, &app));
        }
    });
    Ok(())
}
fn serve(server: &Server, app: &App) {
    for req in server.incoming_requests() {
        let (code, kind, body) = match app.validate(&req) {
            Err(e) => e,
            Ok(()) => {
                let path = req.url().split('?').next().unwrap_or_default();
                if matches!(path, "/api/cctv/frame" | "/api/cctv/proxy") {
                    frames::dispatch(
                        app.frames.as_ref(),
                        app.catalog.as_ref(),
                        path == "/api/cctv/proxy",
                        req,
                    );
                    continue;
                }
                let publisher = match path {
                    "/api/cctv/stream" => Some("stream"),
                    "/api/cctv/texas/snapshot" => Some("texas"),
                    "/api/cctv/budapest/picture" => Some("budapest"),
                    _ => None,
                };
                if let Some(kind) = publisher {
                    sources::dispatch(app.sources.as_ref(), kind, req);
                    continue;
                }
                if let Some(ui) = &app.ui {
                    if !path.starts_with("/api/") || path == "/api/basemap/style" {
                        if let Some(reply) = ui.response(&req) {
                            let _ = req.respond(reply);
                            continue;
                        }
                        error(404, "Unknown interface resource")
                    } else {
                        app.route(&req)
                    }
                } else {
                    app.route(&req)
                }
            }
        };
        let mut reply = if code == 302 {
            let Ok(location) = Header::from_bytes("Location", body.as_bytes()) else {
                let _ = req.respond(Response::empty(502));
                continue;
            };
            let mut redirect = Response::from_data(Vec::new())
                .with_status_code(302)
                .with_header(location);
            if kind == "fallback" {
                redirect.add_header(Header::from_bytes("X-Osiris-Picture", "last-known").unwrap())
            }
            redirect
        } else {
            Response::from_data(body.into_bytes()).with_status_code(code)
        };
        for (key, value) in [
            ("Content-Type", if code == 302 { JSON } else { kind }),
            ("Cache-Control", "no-store"),
            ("X-Content-Type-Options", "nosniff"),
            ("Cross-Origin-Resource-Policy", "same-origin"),
            ("Referrer-Policy", "no-referrer"),
            (
                "Content-Security-Policy",
                "default-src 'none'; img-src 'self' https://imgs.mobilitat.ad https://images.data.gov.sg https://www.tarktee.ee https://aipchile.dgac.gob.cl https://www.road-info-prvs.mlit.go.jp; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'",
            ),
        ] {
            reply.add_header(Header::from_bytes(key, value).expect("static HTTP header"));
        }
        let _ = req.respond(reply);
    }
}
