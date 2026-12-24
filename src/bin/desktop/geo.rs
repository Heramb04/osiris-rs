use super::canvas::*;
use tiny_skia::{FillRule, PathBuilder, Transform};
type Rings = Vec<Vec<[f64; 2]>>;
struct Polygon {
    rings: Rings,
    bounds: [f64; 4],
}
pub struct Polygons(Vec<Polygon>);
impl Polygons {
    pub fn read(data: &str) -> Self {
        let polygons: Vec<Rings> = serde_json::from_str(data).expect("bundled map outlines");
        Self(
            polygons
                .into_iter()
                .map(|rings| {
                    let mut bounds: [f64; 4] = [180., 90., -180., -90.];
                    for &[x, y] in &rings[0] {
                        bounds[0] = bounds[0].min(x);
                        bounds[1] = bounds[1].min(y);
                        bounds[2] = bounds[2].max(x);
                        bounds[3] = bounds[3].max(y);
                    }
                    Polygon { rings, bounds }
                })
                .collect(),
        )
    }
}
pub const LIMIT: f64 = 85.05112878;
pub const MAP_WIDTH: f32 = 886.;
pub const MID_X: f32 = 443.;
pub const MID_Y: f32 = 393.;
pub fn world(lat: f64) -> f64 {
    lat.clamp(-LIMIT, LIMIT).to_radians().tan().asinh() / std::f64::consts::TAU
}
fn latitude(y: f64) -> f64 {
    (y.clamp(-0.5, 0.5) * std::f64::consts::TAU)
        .sinh()
        .atan()
        .to_degrees()
}
pub fn wrap(lng: f64) -> f64 {
    (lng + 180.).rem_euclid(360.) - 180.
}
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub lat: f64,
    pub lng: f64,
    pub zoom: f64,
}
impl Default for View {
    fn default() -> Self {
        Self {
            lat: 23.,
            lng: 10.,
            zoom: 0.,
        }
    }
}
impl View {
    pub fn scale(self) -> f64 {
        842. * self.zoom.exp2()
    }
    fn project(self, lat: f64, offset: f64) -> (f32, f32) {
        let s = self.scale();
        (
            MID_X + (s * offset / 360.) as f32,
            MID_Y + (s * (world(self.lat) - world(lat))) as f32,
        )
    }
    pub fn point(self, lat: f64, lng: f64) -> (f32, f32) {
        self.project(lat, wrap(lng - self.lng))
    }
    pub fn reverse(self, x: f32, y: f32) -> (f64, f64) {
        (
            latitude(world(self.lat) + f64::from(MID_Y - y) / self.scale()),
            wrap(self.lng + 360. * f64::from(x - MID_X) / self.scale()),
        )
    }
    pub fn pan(&mut self, x: f32, y: f32) {
        (self.lat, self.lng) = self.reverse(MID_X + x, MID_Y + y)
    }
    pub fn zoom_at(&mut self, d: f64, x: f32, y: f32) {
        let before = self.reverse(x, y);
        self.zoom = osiris_supervisor::map::zoom_target(self.zoom, d, 0., 15., false, true);
        let after = self.reverse(x, y);
        self.lat = latitude(world(self.lat) + world(before.0) - world(after.0));
        self.lng = wrap(self.lng + before.1 - after.1);
    }
    pub fn render(self, c: &mut Canvas, earth: &Polygons) {
        c.rect(0., 64., MAP_WIDTH, 660., 0x091321);
        let step = ([
            30., 15., 10., 5., 2., 1., 0.5, 0.25, 0.1, 0.05, 0.025, 0.01, 0.005, 0.0025, 0.001,
            0.0005,
        ])[self.zoom as usize];
        for i in -14..=14 {
            let x = (self.lng / step).round() * step + f64::from(i) * step;
            let y = (self.lat / step).round() * step + f64::from(i) * step;
            let (px, py) = self.point(y, x);
            if px > 0. && px < MAP_WIDTH {
                c.line((px, 64.), (px, 724.), 0x142438);
            }
            if py > 64. && py < 724. && y.abs() < LIMIT {
                c.line((0., py), (MAP_WIDTH, py), 0x142438);
            }
        }
        let fill = paint(0x192e41);
        let south = self.reverse(MID_X, 725.).0;
        let north = self.reverse(MID_X, 63.).0;
        let half = 180. * f64::from(MAP_WIDTH) / self.scale();
        for poly in &earth.0 {
            let [west, s, east, n] = poly.bounds;
            if s > north
                || n < south
                || wrap((west + east) / 2. - self.lng).abs() > half + (east - west) / 2.
            {
                continue;
            }
            let mut path = PathBuilder::new();
            let mut any = false;
            for ring in &poly.rings {
                let mut last = 0.;
                let mut unwrapped = 0.;
                for (i, [lng, lat]) in ring.iter().copied().enumerate() {
                    if i == 0 {
                        unwrapped = wrap(lng - self.lng)
                    } else {
                        unwrapped += wrap(lng - last)
                    }
                    last = lng;
                    let (x, y) = self.project(lat, unwrapped);
                    if i == 0 {
                        path.move_to(x, y);
                        any = true
                    } else {
                        path.line_to(x, y)
                    }
                }
                path.close();
            }
            if !any {
                continue;
            }
            let Some(path) = path.finish() else { continue };
            let b = path.bounds();
            if b.bottom() < 64. || b.top() > 724. {
                continue;
            }
            for shift in [-1., 0., 1.] {
                let dx = shift * self.scale() as f32;
                if b.right() + dx < 0. || b.left() + dx > MAP_WIDTH {
                    continue;
                }
                let transform = Transform::from_translate(dx, 0.);
                c.pixels
                    .fill_path(&path, &fill, FillRule::EvenOdd, transform, None);
                c.pixels.stroke_path(
                    &path,
                    &paint(0x43627b),
                    &tiny_skia::Stroke {
                        width: 0.85,
                        ..Default::default()
                    },
                    transform,
                    None,
                );
            }
        }
        c.rect(0., 65., MAP_WIDTH, 25., 0x0b1726);
        let mut previous = -80.;
        for i in -12..=12 {
            let x = (self.lng / step).round() * step + f64::from(i) * step;
            let px = MID_X + (self.scale() * (x - self.lng) / 360.) as f32;
            if px > 10. && px < MAP_WIDTH - 56. && px - previous > 58. {
                c.text(px as i32, 82, 10, 0x83a4bc, &format!("{:.2}°", wrap(x)), 60);
                previous = px;
            }
        }
        if self.zoom < 1. {
            for (label, lat, lng) in [
                ("NORTH ATLANTIC", 31., -43.),
                ("PACIFIC", -6., -139.),
                ("INDIAN OCEAN", -18., 68.),
            ] {
                let (x, y) = self.point(lat, lng);
                c.text(x as i32 - 39, y as i32, 10, 0x548099, label, 110);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_wrap_and_zoom_anchor() {
        let mut v = View {
            lat: 12.,
            lng: 178.,
            zoom: 2.,
        };
        for (a, b) in [(10., -177.), (40., 175.), (0., -179.999)] {
            let (x, y) = v.point(a, b);
            let (lat, lng) = v.reverse(x, y);
            assert!((lat - a).abs() < 0.0001 && (lng - b).abs() < 0.0001);
        }
        let old = v.reverse(321., 290.);
        v.zoom_at(1., 321., 290.);
        let new = v.reverse(321., 290.);
        assert!((old.0 - new.0).abs() < 1e-7 && (old.1 - new.1).abs() < 1e-7);
        v.pan(300000., 90000.);
        assert!(v.lng.abs() <= 180. && v.lat.abs() <= LIMIT);
    }
}
