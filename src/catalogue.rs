//! Camera catalogue primitives. No fetching, decoding or model access.
//! Spherical distance follows the original Osiris formula (docs/UPSTREAM-LICENSE).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Hls,
    Mjpeg,
    Mp4,
    Jpg,
    Iframe,
}

impl Format {
    pub const ALL: [Self; 5] = [Self::Hls, Self::Mjpeg, Self::Mp4, Self::Jpg, Self::Iframe];
    pub const LIVE: [Self; 2] = [Self::Hls, Self::Mjpeg];
    pub fn name(self) -> &'static str {
        match self {
            Self::Hls => "hls",
            Self::Mjpeg => "mjpeg",
            Self::Mp4 => "mp4",
            Self::Jpg => "jpg",
            Self::Iframe => "iframe",
        }
    }
}

/// Longitude comes first to match GeoJSON coordinates.
#[derive(Debug, Copy, Clone)]
pub struct Point {
    lon: f64,
    lat: f64,
}
impl Point {
    pub fn new(lon: f64, lat: f64) -> Option<Self> {
        ((-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat))
            .then_some(Self { lon, lat })
    }
    pub fn distance_km(self, other: Self) -> f64 {
        let half_lat = ((other.lat - self.lat).to_radians() / 2.0).sin();
        let half_lon = ((other.lon - self.lon).to_radians() / 2.0).sin();
        let s = half_lat * half_lat
            + self.lat.to_radians().cos() * other.lat.to_radians().cos() * half_lon.powi(2);
        2.0 * 6371.0 * s.sqrt().min(1.0).asin()
    }
}

/// Only the presence of each type of link is relevant to format selection.
#[derive(Debug)]
pub struct Camera<'a> {
    pub id: usize,
    pub kind: Option<&'a str>,
    pub feed: bool,
    pub stream: bool,
    pub external: bool,
    pub location: Point,
}
impl Camera<'_> {
    pub fn format(&self) -> Format {
        if !self.feed && !self.stream && self.external {
            return Format::Iframe;
        }
        let key = self
            .kind
            .unwrap_or("jpg")
            .trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
        Format::ALL
            .into_iter()
            .find(|f| key.eq_ignore_ascii_case(f.name()))
            .unwrap_or(Format::Jpg)
    }
}

/// Counts in the order of Format::ALL.
pub fn counts(rows: &[Camera<'_>]) -> [usize; 5] {
    let mut out = [0; 5];
    for row in rows {
        out[row.format() as usize] += 1;
    }
    out
}

/// Borrow the selected rows in input order. No copies of metadata or link strings.
pub fn select<'r, 'a>(rows: &'r [Camera<'a>], formats: &[Format]) -> Vec<&'r Camera<'a>> {
    rows.iter()
        .filter(|r| formats.contains(&r.format()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn point(lon: f64, lat: f64) -> Point {
        Point::new(lon, lat).unwrap()
    }
    #[test]
    fn distance_extremes_and_invalid_coordinates() {
        let origin = point(0., 0.);
        assert_eq!(origin.distance_km(origin), 0.);
        assert!((origin.distance_km(point(180., 0.)) - 6371. * std::f64::consts::PI).abs() < 1e-8);
        assert!((point(179., 0.).distance_km(point(-179., 0.)) - 222.389853).abs() < 1e-5);
        assert!(point(15., 90.).distance_km(point(-30., 90.)) < 1e-8);
        for (lon, lat) in [(181., 0.), (0., -91.), (0., f64::NAN), (f64::INFINITY, 0.)] {
            assert!(Point::new(lon, lat).is_none());
        }
    }
    #[test]
    fn precedence_normalization_and_filter_order() {
        let rows = [
            (None, false, false, false),
            (Some(" HLS "), false, true, true),
            (Some("mp4"), false, false, true),
            (Some("MJPEG"), true, false, false),
            (Some("webrtc"), true, false, true),
            (Some("mp4"), true, false, true),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, (kind, feed, stream, external))| Camera {
            id,
            kind,
            feed,
            stream,
            external,
            location: point(0., 0.),
        })
        .collect::<Vec<_>>();
        assert_eq!(counts(&rows), [1, 1, 1, 2, 1]);
        for (mask, expected) in [
            (&Format::LIVE[..], vec![1, 3]),
            (&[Format::Mp4, Format::Jpg], vec![0, 4, 5]),
            (&Format::ALL, vec![0, 1, 2, 3, 4, 5]),
            (&[], vec![]),
        ] {
            assert_eq!(
                select(&rows, mask).iter().map(|r| r.id).collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(counts(&[]), [0; 5]);
    }
}
