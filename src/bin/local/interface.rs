//! Serve a trusted, immutable production build without exposing the source or server.
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};
use tiny_http::{Header, Request, Response};

pub struct Interface {
    pages: PathBuf,
    chunks: PathBuf,
    public: PathBuf,
    style: PathBuf,
    online: bool,
}

fn clean(name: &str) -> bool {
    name.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    })
}

fn mime(path: &str) -> Option<&'static str> {
    Some(match path.rsplit_once('.')?.1 {
        "html" => super::HTML,
        "rsc" => "text/x-component",
        "js" | "mjs" | "ts" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => super::JSON,
        "wasm" => "application/wasm",
        "woff2" => "font/woff2",
        "ico" => "image/x-icon",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "webmanifest" => "application/manifest+json",
        "xml" => "application/xml",
        "txt" => "text/plain; charset=utf-8",
        "onnx" => "application/octet-stream",
        _ => return None,
    })
}

fn confined(root: &Path, name: &str) -> Option<PathBuf> {
    if !clean(name) {
        return None;
    }
    let file = root.join(name);
    if file.canonicalize().ok()? != file {
        return None;
    }
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.len() <= 32 * 1024 * 1024).then_some(file)
}

impl Interface {
    pub fn load(build: &str, online: bool) -> Result<Self, &'static str> {
        let root = fs::canonicalize(build).map_err(|_| "Missing interface build")?;
        let dir = |name: &str| {
            let path = root.join(name);
            if path.is_dir() && path.canonicalize().ok().as_ref() == Some(&path) {
                Ok(path)
            } else {
                Err(
                    "Expected a trusted standalone build with public, .next/static and .next/server/app directories",
                )
            }
        };
        let ui = Self {
            pages: dir(".next/server/app")?,
            chunks: dir(".next/static")?,
            public: dir("public")?,
            style: confined(&root, "src/lib/basemap/dark-matter-backup.json")
                .ok_or("Missing src/lib/basemap/dark-matter-backup.json from the original build")?,
            online,
        };
        confined(&ui.pages, "index.html").ok_or("Missing original dashboard")?;
        Ok(ui)
    }

    fn resolve(
        &self,
        url: &str,
        rsc: bool,
        segment: Option<&str>,
    ) -> Option<(PathBuf, &'static str)> {
        if url == "/api/basemap/style" {
            return Some((self.style.clone(), super::JSON));
        }
        let page = match url {
            "/" => Some("index"),
            "/docs" => Some("docs"),
            "/privacy" => Some("privacy"),
            _ => None,
        };
        if let Some(page) = page {
            let name = if !rsc {
                format!("{page}.html")
            } else if let Some(part) = segment {
                let suffix = match part {
                    "/_tree" | "/_full" => part,
                    "/__PAGE__" if page == "index" => part,
                    "/docs/__PAGE__" if page == "docs" => part,
                    "/privacy/__PAGE__" if page == "privacy" => part,
                    _ => return None,
                };
                format!("{page}.segments{suffix}.segment.rsc")
            } else {
                format!("{page}.rsc")
            };
            return Some((confined(&self.pages, &name)?, mime(&name)?));
        }
        let (root, name) = if let Some(name) = url.strip_prefix("/_next/static/") {
            (&self.chunks, name)
        } else {
            let name = url.strip_prefix('/')?;
            if name.contains('/')
                && !["data/", "vendor/", "local-fonts/"]
                    .iter()
                    .any(|p| name.starts_with(p))
            {
                return None;
            }
            (&self.public, name)
        };
        let kind = mime(name)?;
        if name.ends_with(".html") || name.ends_with(".rsc") {
            return None;
        }
        Some((confined(root, name)?, kind))
    }

    pub fn response(&self, req: &Request) -> Option<Response<File>> {
        let url = req.url().split('?').next()?;
        let header = |name| {
            req.headers()
                .iter()
                .find(|h| h.field.equiv(name))
                .map(|h| h.value.as_str())
        };
        let (file, kind) = self.resolve(
            url,
            header("RSC") == Some("1"),
            header("Next-Router-Segment-Prefetch"),
        )?;
        let mut reply = Response::from_file(File::open(file).ok()?);
        let remote = if self.online { " https:" } else { "" };
        let policy = format!(
            "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'self' 'unsafe-inline'; worker-src 'self' blob:; connect-src 'self' blob: data:{remote}; img-src 'self' data: blob:{remote}; media-src 'self' blob:{remote}; frame-src 'self'{remote}; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'"
        );
        let cache = if url.starts_with("/_next/static/") || url.starts_with("/vendor/") {
            "private, max-age=31536000, immutable"
        } else {
            "no-store"
        };
        for (key, value) in [
            ("Content-Type", kind),
            ("Cache-Control", cache),
            ("Vary", "RSC, Next-Router-Segment-Prefetch"),
            ("X-Content-Type-Options", "nosniff"),
            ("Referrer-Policy", "no-referrer"),
            ("Cross-Origin-Resource-Policy", "same-origin"),
            ("Content-Security-Policy", &policy),
            (
                "Permissions-Policy",
                "geolocation=(self), microphone=(self), camera=(), payment=(), usb=(), display-capture=()",
            ),
        ] {
            reply.add_header(Header::from_bytes(key, value).expect("static header"))
        }
        Some(reply)
    }
}
