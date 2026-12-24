//! Fetch public HLS segments in Rust. FFmpeg only sees MPEG-TS through a pipe.
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
const W: usize = 416;
const H: usize = 234;
const BYTES: usize = W * H * 3;
const MAX_SEGMENT: u64 = 6 * 1024 * 1024;
type Result<T> = std::result::Result<T, &'static str>;
static FETCHING: AtomicBool = AtomicBool::new(false);
struct FetchSlot;
impl Drop for FetchSlot {
    fn drop(&mut self) {
        FETCHING.store(false, Ordering::Release)
    }
}

fn numeric(host: &str, prefix: &str, domain: &str) -> bool {
    host.strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(domain))
        .is_some_and(|n| !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()))
}
fn component(s: &str) -> bool {
    !matches!(s, "" | "." | "..")
        && s.len() <= 200
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
}
pub fn allowed(url: &str) -> bool {
    let Some((host, path)) = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    if path.len() > 512 || !path.ends_with("/playlist.m3u8") || !path.split('/').all(component) {
        return false;
    }
    match host {
        "wzmedia.dot.ca.gov" => path.starts_with('D') && path.contains(".stream/"),
        "video.dot.state.mn.us" => path.starts_with("public/"),
        "video.iowadot.gov" => path.starts_with("hls/"),
        "video.deldot.gov" => path.starts_with("live/"),
        _ => {
            (numeric(host, "media-sfs", ".vdotcameras.com")
                || numeric(host, "s", ".nysdot.skyvdn.com"))
                && path.starts_with("rtplive/")
        }
    }
}

fn fetch(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>> {
    let mut res = agent
        .get(url)
        .header(
            "User-Agent",
            "Osiris-RS/0.1 (https://github.com/Heramb04/osiris-rs)",
        )
        .call()
        .map_err(|_| "Camera connection failed")?;
    if !res.status().is_success() {
        return Err("Camera did not accept the request");
    }
    res.body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|_| "Read failed or camera response too large")
}
fn playlist(bytes: &[u8], extension: &str) -> Result<Vec<String>> {
    let text = std::str::from_utf8(bytes).map_err(|_| "Invalid HLS text")?;
    if text.lines().next().map(str::trim) != Some("#EXTM3U") {
        return Err("Expected an HLS playlist");
    }
    let mut items = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with("#EXT-X-KEY:")
            || line.starts_with("#EXT-X-MAP:")
            || line.starts_with("#EXT-X-BYTERANGE:")
        {
            return Err("Unsupported HLS variant");
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !component(line) || !line.ends_with(extension) || items.len() >= 256 {
            return Err("Unsupported segment location");
        }
        items.push(line.to_owned())
    }
    if items.is_empty() {
        return Err("No current HLS segments");
    }
    Ok(items)
}
fn pump(url: &str, stop: &AtomicBool, mut pipe: impl Write) -> Result<()> {
    if !allowed(url) {
        return Err("Unavailable provider");
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(7)))
        .build()
        .into();
    let base = url.rsplit_once('/').unwrap().0;
    let start = fetch(&agent, url, 128 * 1024)?;
    let master = std::str::from_utf8(&start).map_err(|_| "Invalid HLS text")?;
    let (index, mut first) = if master.contains("#EXT-X-STREAM-INF:") {
        let file = playlist(&start, ".m3u8")?.remove(0);
        (format!("{base}/{file}"), None)
    } else {
        (url.to_owned(), Some(start))
    };
    let mut last: Option<String> = None;
    let mut last_new = Instant::now();
    while !stop.load(Ordering::Acquire) {
        let bytes = match first.take() {
            Some(buf) => buf,
            None => fetch(&agent, &index, 128 * 1024)?,
        };
        let entries = playlist(&bytes, ".ts")?;
        let next = last
            .as_ref()
            .and_then(|s| entries.iter().position(|r| r == s))
            .map(|i| i + 1)
            .unwrap_or(entries.len() - 1);
        for file in &entries[next..] {
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            let bytes = fetch(&agent, &format!("{base}/{file}"), MAX_SEGMENT)?;
            if bytes.len() < 188 || bytes[0] != 0x47 {
                return Err("Expected an MPEG-TS video segment");
            }
            pipe.write_all(&bytes).map_err(|_| "Decoder stopped")?;
            last = Some(file.clone());
            last_new = Instant::now();
        }
        if last_new.elapsed() > Duration::from_secs(30) {
            return Err("Stream stopped advancing");
        }
        for _ in 0..12 {
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    Ok(())
}
#[derive(Default)]
struct Latest {
    sequence: u64,
    pixels: Vec<u8>,
    error: Option<&'static str>,
    at: Option<Instant>,
}
pub struct Player {
    child: Child,
    stop: Arc<AtomicBool>,
    shared: Arc<Mutex<Latest>>,
    created: Instant,
    pub sequence: u64,
    pub current: Vec<u8>,
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Player {
    pub fn start(url: String) -> Result<Self> {
        if !allowed(&url) {
            return Err("This provider is not supported in the native player");
        }
        if FETCHING.swap(true, Ordering::AcqRel) {
            return Err("Previous stream is closing. Retry shortly.");
        }
        let slot = FetchSlot;
        Self::spawn(move |stop, pipe| {
            let _slot = slot;
            pump(&url, stop, pipe)
        })
    }
    fn spawn(
        input: impl FnOnce(&AtomicBool, std::process::ChildStdin) -> Result<()> + Send + 'static,
    ) -> Result<Self> {
        let mut child=Command::new("/usr/bin/ffmpeg")
            .args(["-nostdin","-hide_banner","-loglevel","error","-max_alloc","33554432","-filter_threads","1",
            "-protocol_whitelist","pipe","-hwaccel","none","-threads","1","-probesize","524288","-analyzeduration","1500000",
            "-re","-f","mpegts","-i","pipe:0","-map","0:v:0","-an","-sn","-dn",
            "-vf","fps=6,scale=416:234:force_original_aspect_ratio=decrease,pad=416:234:(ow-iw)/2:(oh-ih)/2",
            "-pix_fmt","rgb24","-threads","1","-f","rawvideo","pipe:1"])
            .env_remove("FFREPORT").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn().map_err(|_|"CPU video decoder is unavailable")?;
        let pipe = child.stdin.take().unwrap();
        let mut reader = child.stdout.take().unwrap();
        let shared = Arc::new(Mutex::new(Latest::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let message = shared.clone();
        thread::spawn(move || {
            if let Err(e) = input(&stopping, pipe) {
                message.lock().unwrap().error = Some(e)
            }
        });
        let output = shared.clone();
        thread::spawn(move || {
            let mut bytes = vec![0; BYTES];
            while reader.read_exact(&mut bytes).is_ok() {
                let mut last = output.lock().unwrap();
                last.sequence += 1;
                last.at = Some(Instant::now());
                std::mem::swap(&mut last.pixels, &mut bytes);
                bytes.resize(BYTES, 0);
            }
        });
        Ok(Self {
            child,
            stop,
            shared,
            created: Instant::now(),
            sequence: 0,
            current: Vec::new(),
        })
    }
    pub fn poll(&mut self) -> Result<bool> {
        let mut last = self.shared.lock().unwrap();
        if let Some(e) = last.error {
            return Err(e);
        }
        if self.sequence != last.sequence {
            self.sequence = last.sequence;
            std::mem::swap(&mut self.current, &mut last.pixels);
            return Ok(true);
        }
        if self
            .child
            .try_wait()
            .map_err(|_| "Decoder check failed")?
            .is_some()
        {
            return Err("Stream ended or failed to decode");
        }
        if last.at.unwrap_or(self.created).elapsed() > Duration::from_secs(24) {
            return Err("No new frame received");
        }
        Ok(false)
    }
    pub fn draw(&self, c: &mut super::Canvas) {
        use super::canvas::*;
        c.rect(18., 368., 424., 278., BG);
        c.text(28, 393, 13, GOLD, "PUBLIC CAMERA    /    HLS", 260);
        let status = if self.sequence == 0 {
            "Connecting".into()
        } else {
            format!("Frame {}", self.sequence)
        };
        c.text(321, 393, 12, CYAN, &status, 115);
        if self.current.len() != BYTES {
            return;
        }
        let stride = c.pixels.width() as usize;
        let buf = c.pixels.data_mut();
        for y in 0..H {
            for x in 0..W {
                let src = (y * W + x) * 3;
                let dst = ((y + 405) * stride + x + 22) * 4;
                buf[dst..dst + 3].copy_from_slice(&self.current[src..src + 3]);
            }
        }
    }
}
pub fn check(mut p: Player) -> Result<()> {
    let start = Instant::now();
    let mut seen = 0;
    let mut changed = 0;
    let mut previous = Vec::new();
    while start.elapsed() < Duration::from_secs(35) {
        if p.poll()? {
            if !previous.is_empty() && p.current != previous {
                changed += 1
            }
            previous.clone_from(&p.current);
            seen += 1;
            if seen >= 12 && changed > 0 {
                println!(
                    "Video advanced: {seen} frames, {changed} changed, {:.2} seconds, CPU only",
                    start.elapsed().as_secs_f64()
                );
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
    Err("Could not verify changing frames")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decoder_advances_and_is_reaped() {
        let ffmpeg = std::path::Path::new("/usr/bin/ffmpeg");
        if !ffmpeg.exists() && std::env::var_os("OSIRIS_REQUIRE_DECODER").is_none() {
            return;
        }
        let fixture = Command::new(ffmpeg)
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=96x64:rate=12:duration=5",
                "-threads",
                "1",
                "-an",
                "-c:v",
                "mpeg2video",
                "-f",
                "mpegts",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(fixture.status.success());
        let player = Player::spawn(move |_, mut stdin| {
            stdin
                .write_all(&fixture.stdout)
                .map_err(|_| "fixture write failed")
        })
        .unwrap();
        let pid = player.child.id();
        check(player).unwrap();
        #[cfg(target_os = "linux")]
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
    }
    #[test]
    fn fixed_https_sources_and_segments() {
        assert!(allowed(
            "https://media-sfs8.vdotcameras.com/rtplive/Fixture/playlist.m3u8"
        ));
        for url in [
            "http://media-sfs8.vdotcameras.com/rtplive/a/playlist.m3u8",
            "https://media-sfs8.vdotcameras.com.other.invalid/rtplive/a/playlist.m3u8",
            "https://video.iowadot.gov/hls/../a/playlist.m3u8",
        ] {
            assert!(!allowed(url));
        }
        for path in [
            "../a.ts",
            "https://example.invalid/a.ts",
            "a.ts?query",
            "/a.ts",
            "a.m3u8",
        ] {
            assert!(playlist(format!("#EXTM3U\n{path}").as_bytes(), ".ts").is_err())
        }
        assert_eq!(
            playlist(b"#EXTM3U\n#EXTINF:3,\npart-1.ts\npart-2.ts", ".ts")
                .unwrap()
                .len(),
            2
        );
        assert!(playlist(b"#EXTM3U\n#EXT-X-KEY:METHOD=AES-128\na.ts", ".ts").is_err());
    }
}
