//! Camera preview media selection, independent from decoder availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Media<'a> {
    pub kind: &'static str,
    pub url: &'a str,
    pub video: bool,
    pub refresh: u32,
}
pub fn preview<'a>(
    declared: Option<&str>,
    feed: Option<&'a str>,
    stream: Option<&'a str>,
) -> Option<Media<'a>> {
    let kind = declared.unwrap_or("jpg");
    let kind = ["jpg", "hls", "mp4", "mjpeg"]
        .into_iter()
        .find(|f| kind.eq_ignore_ascii_case(f))?;
    let trim = |c: char| c.is_whitespace() || c == '\u{feff}';
    let url = feed
        .filter(|_| kind == "jpg")
        .map(|s| s.trim_matches(trim))
        .filter(|s| !s.is_empty())
        .or_else(|| {
            stream
                .map(|s| s.trim_matches(trim))
                .filter(|s| !s.is_empty())
        })?;
    let video = matches!(kind, "hls" | "mp4");
    let refresh = match kind {
        "jpg" => 15000,
        "mp4" => 60000,
        _ => 0,
    };
    Some(Media {
        kind,
        url,
        video,
        refresh,
    })
}
