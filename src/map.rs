//! Geometry and decision rules shared by native tests and the browser module.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tile {
    pub x: f64,
    pub y: f64,
    pub flipped: bool,
    pub anchored: bool,
}
#[derive(Clone, Copy)]
pub struct Geometry {
    pub width: f64,
    pub height: f64,
    pub gap: f64,
}
pub const CCTV: Geometry = Geometry {
    width: 176.,
    height: 119.,
    gap: 26.,
};
pub const MAX_TILES: usize = 8;
pub const MAX_VIDEO: usize = 4;
pub const MIN_ZOOM: f64 = 13.;
pub const HOLD_MS: u32 = 280;
pub const TICK_MS: u32 = 200;

impl Geometry {
    pub fn place(self, x: f64, y: f64, width: f64, height: f64) -> Tile {
        let above = y - self.height - self.gap;
        let flipped = above < 96.;
        let left = x - self.width / 2.;
        let top = if flipped { y + self.gap } else { above };
        let x = left.max(60.).min((width - self.width - 60.).max(60.));
        let y = top.max(96.).min((height - self.height - 156.).max(96.));
        Tile {
            x,
            y,
            flipped,
            anchored: (x - left).abs() < 1. && (y - top).abs() < 1.,
        }
    }
    pub fn overlap(self, a: Tile, b: Tile) -> bool {
        (a.x - b.x).abs() < self.width + 8. && (a.y - b.y).abs() < self.height + self.gap
    }
}

#[derive(Debug)]
struct Candidate {
    position: Tile,
    distance: f64,
    index: u32,
    video: bool,
}
#[derive(Default)]
pub struct Selection {
    candidates: Vec<Candidate>,
    width: f64,
    height: f64,
}
impl Selection {
    pub fn reset(&mut self, width: f64, height: f64) {
        self.candidates.clear();
        self.width = width;
        self.height = height;
    }
    /// Input indices must be in render order. Only projected points cross into Rust.
    pub fn add(&mut self, index: u32, x: f64, y: f64, video: bool) {
        let position = CCTV.place(x, y, self.width, self.height);
        let distance = (x - self.width / 2.).powi(2) + (y - self.height / 2.).powi(2);
        self.candidates.push(Candidate {
            position,
            distance,
            index,
            video,
        });
    }
    pub fn pick(&mut self) -> Vec<u32> {
        self.candidates.sort_unstable_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then(a.index.cmp(&b.index))
        });
        let mut positions = Vec::with_capacity(MAX_TILES);
        let mut indices = Vec::with_capacity(MAX_TILES);
        let mut videos = 0;
        for c in &self.candidates {
            if indices.len() == MAX_TILES {
                break;
            }
            if c.video && videos == MAX_VIDEO {
                continue;
            }
            if positions.iter().any(|&p| CCTV.overlap(p, c.position)) {
                continue;
            }
            positions.push(c.position);
            indices.push(c.index);
            videos += usize::from(c.video);
        }
        indices
    }
}

/// Rates and durations match MapLibre's existing button controls.
pub fn duration(held: bool, reduced: bool) -> u32 {
    if reduced {
        0
    } else if held {
        400
    } else {
        240
    }
}
pub fn delta(zoom: bool, held: bool, reduced: bool, direction: f64) -> f64 {
    if !held {
        return direction * if zoom { 1. } else { 220. };
    }
    let seconds = if reduced { TICK_MS as f64 } else { 400. } / 1000.;
    direction * if zoom { 1.6 } else { 640. } * seconds
}
pub fn zoom_target(
    start: f64,
    direction: f64,
    min: f64,
    max: f64,
    held: bool,
    reduced: bool,
) -> f64 {
    (start + delta(true, held, reduced, direction))
        .min(max)
        .max(min)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_video_slots_separately_and_retains_render_order() {
        let mut s = Selection::default();
        s.reset(3000., 1000.);
        for (i, x) in [
            1400., 1600., 1200., 1800., 1000., 2000., 800., 2200., 600., 2400., 400.,
        ]
        .into_iter()
        .enumerate()
        {
            s.add(i as u32, x, 500., i < 6);
        }
        assert_eq!(s.pick(), [0, 1, 2, 3, 6, 7, 8, 9]);
        s.reset(300., 260.);
        assert!(s.pick().is_empty());
    }
    #[test]
    fn clamped_neighbours_collide_and_touching_edges_are_allowed() {
        let a = CCTV.place(-30., 30., 900., 720.);
        let b = CCTV.place(10., 30., 900., 720.);
        assert!(a.flipped && !a.anchored && CCTV.overlap(a, b));
        assert!(!CCTV.overlap(a, Tile { x: a.x + 184., ..a }));
        assert!(!CCTV.overlap(a, Tile { y: a.y + 145., ..a }));
    }
    #[test]
    fn reduced_motion_uses_one_tick_distance() {
        assert_eq!(delta(false, true, true, -1.), -128.);
        assert_eq!(delta(false, true, false, 1.), 256.);
        assert_eq!(zoom_target(17.9, 1., 1.5, 18., true, false), 18.);
        assert_eq!(duration(true, true), 0);
    }
}
