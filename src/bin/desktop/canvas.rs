use fontdue::{Font, FontSettings, Metrics};
use std::{collections::HashMap, fs, path::Path};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};
pub const BG: u32 = 0x080e18;
pub const PANEL: u32 = 0x0d1624;
pub const LINE: u32 = 0x23354b;
pub const GOLD: u32 = 0xf5cb67;
pub const TEXT: u32 = 0xe3edf5;
pub const PALE: u32 = 0x91a8bc;
pub const CYAN: u32 = 0x53d9d5;
pub const GREEN: u32 = 0x61dfa8;
pub fn paint(rgb: u32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255);
    paint.anti_alias = true;
    paint
}
pub struct Canvas {
    pub pixels: Pixmap,
    font: Font,
    cache: HashMap<(char, u16), (Metrics, Vec<u8>)>,
}
impl Canvas {
    pub fn new(width: u32, height: u32, path: Option<&str>) -> Result<Self, String> {
        let default = [
            "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
        ];
        let name = path
            .or_else(|| default.into_iter().find(|f| Path::new(f).is_file()))
            .ok_or("No compatible system font. Supply --font FILE.ttf")?;
        let bytes = fs::read(name).map_err(|e| e.to_string())?;
        let font = Font::from_bytes(bytes, FontSettings::default()).map_err(str::to_owned)?;
        Ok(Self {
            font,
            pixels: Pixmap::new(width, height).ok_or("invalid dimensions")?,
            cache: HashMap::new(),
        })
    }
    pub fn clear(&mut self) {
        self.pixels.fill(Color::from_rgba8(8, 14, 24, 255))
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            self.pixels
                .fill_rect(rect, &paint(rgb), Transform::identity(), None);
        }
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, rgb: u32) {
        if let Some(path) = PathBuilder::from_circle(x, y, r) {
            self.pixels.fill_path(
                &path,
                &paint(rgb),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    pub fn stroke(&mut self, path: &tiny_skia::Path, color: u32, width: f32) {
        self.pixels.stroke_path(
            path,
            &paint(color),
            &Stroke {
                width,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), color: u32) {
        let mut path = PathBuilder::new();
        path.move_to(a.0, a.1);
        path.line_to(b.0, b.1);
        if let Some(path) = path.finish() {
            self.stroke(&path, color, 1.)
        }
    }
    pub fn text(&mut self, mut x: i32, baseline: i32, size: u16, rgb: u32, s: &str, max: i32) {
        let w = self.pixels.width() as i32;
        let h = self.pixels.height() as i32;
        let data = self.pixels.data_mut();
        let limit = x + max;
        let channels = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
        for c in s.chars() {
            let (m, alpha) = self
                .cache
                .entry((c, size))
                .or_insert_with(|| self.font.rasterize(c, size as f32));
            if x + m.width as i32 > limit {
                break;
            }
            let y = baseline - m.height as i32 - m.ymin;
            for j in 0..m.height {
                let py = y + j as i32;
                if py < 0 || py >= h {
                    continue;
                }
                for i in 0..m.width {
                    let px = x + m.xmin + i as i32;
                    if px < 0 || px >= w {
                        continue;
                    }
                    let a = u16::from(alpha[j * m.width + i]);
                    if a == 0 {
                        continue;
                    }
                    let start = (py * w + px) as usize * 4;
                    for k in 0..3 {
                        data[start + k] = ((u16::from(channels[k]) * a
                            + u16::from(data[start + k]) * (255 - a))
                            / 255) as u8;
                    }
                }
            }
            x += m.advance_width.round() as i32;
        }
    }
}
