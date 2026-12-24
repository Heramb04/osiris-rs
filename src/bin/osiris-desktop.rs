//! Native, opt-in X11 desktop with headless software rendering.
#[path = "desktop/canvas.rs"]
mod canvas;
#[path = "desktop/directory.rs"]
mod directory;
#[path = "desktop/geo.rs"]
mod geo;
#[path = "desktop/playback.rs"]
mod playback;
use canvas::*;
use directory::Marker;
use geo::{MAP_WIDTH, MID_X, MID_Y, Polygons, View};
use minifb::{InputCallback, Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use osiris_supervisor::places::{Place, Places};
use std::{cell::RefCell, error::Error, rc::Rc};
const W: usize = 1200;
const H: usize = 760;
const FILTERS: [&str; 7] = ["all", "live", "hls", "mjpeg", "mp4", "jpg", "iframe"];
const CITIES: [&str; 6] = [
    "Tokyo",
    "London",
    "Lyon",
    "Singapore",
    "New York City",
    "São Paulo",
];
struct Model {
    allow_video: bool,
    player: Option<playback::Player>,
    stream: Option<String>,
    problem: Option<&'static str>,
    earth: Polygons,
    detail: Option<Polygons>,
    places: Places,
    cameras: Vec<Marker>,
    view: View,
    query: String,
    selected: String,
    focus: Option<(f64, f64)>,
    formats: usize,
    cities: bool,
    show: bool,
    matches: Vec<(String, String, f64, f64, f64)>,
    markers: Vec<(f32, f32, usize)>,
}
fn row(p: &Place) -> (String, String, f64, f64, f64) {
    let zoom = match p.kind {
        "city" => 8.,
        "region" => 4.,
        _ => 2.,
    };
    (
        p.name.clone(),
        if p.kind == "region" {
            format!("Region · {}", p.country)
        } else if p.kind == "country" {
            "Country".into()
        } else if p.region.is_empty() || p.region == p.name {
            p.country.clone()
        } else {
            format!("{}, {}", p.region, p.country)
        },
        p.lat,
        p.lng,
        zoom,
    )
}
impl Model {
    fn new(cameras: Vec<Marker>) -> Self {
        let mut model = Self {
            allow_video: false,
            player: None,
            stream: None,
            problem: None,
            earth: Polygons::read(include_str!("../../assets/earth.json")),
            detail: None,
            places: Places::load(),
            cameras,
            view: View::default(),
            query: String::new(),
            selected: String::new(),
            focus: None,
            formats: 0,
            cities: true,
            show: true,
            matches: vec![],
            markers: vec![],
        };
        model.search();
        model
    }
    fn search(&mut self) {
        let text = self.query.trim();
        let lower = text.to_lowercase();
        let q = ["zoom into ", "zoom to ", "go to ", "show me ", "fly to "]
            .iter()
            .find_map(|prefix| lower.strip_prefix(prefix))
            .unwrap_or(&lower);
        self.matches = if q.is_empty() {
            CITIES
                .iter()
                .filter_map(|key| {
                    self.places
                        .named(key, &[])
                        .into_iter()
                        .find(|p| p.kind == "city")
                })
                .map(row)
                .collect()
        } else {
            self.places.search(q, 6).into_iter().map(row).collect()
        };
    }
    fn select(&mut self, i: usize) {
        self.close_camera();
        if let Some((s, label, lat, lng, z)) = self.matches.get(i) {
            self.view = View {
                lat: *lat,
                lng: *lng,
                zoom: *z,
            };
            self.focus = Some((*lat, *lng));
            self.selected = format!("{s} · {label}");
        }
    }
    fn submit(&mut self) {
        let text = self.query.trim().to_lowercase();
        let filter = text
            .strip_prefix("show only ")
            .or_else(|| text.strip_prefix("show me only "));
        if let Some(format) = filter.and_then(|s| {
            FILTERS
                .iter()
                .position(|f| *f == s.trim_end_matches(" cameras"))
        }) {
            self.formats = format;
            self.show = true;
            self.query.clear();
            self.search()
        } else {
            self.select(0)
        }
    }
    fn close_camera(&mut self) {
        self.player = None;
        self.stream = None;
        self.problem = None;
    }
    fn video_toggle(&mut self) {
        if self.player.take().is_some() {
            return;
        }
        self.problem = None;
        if !self.allow_video {
            self.problem = Some("Enable --video to play public HLS feeds");
            return;
        }
        let Some(url) = self.stream.clone() else {
            return;
        };
        match playback::Player::start(url) {
            Ok(player) => self.player = Some(player),
            Err(e) => self.problem = Some(e),
        }
    }
    fn home(&mut self) {
        self.close_camera();
        self.view = View::default();
        self.selected.clear();
        self.focus = None;
        self.query.clear();
        self.search()
    }
    fn click(&mut self, x: f32, y: f32) {
        if x >= MAP_WIDTH {
            if !(904.0..1182.0).contains(&x) {
                return;
            }
            if (201.0..459.0).contains(&y) {
                self.select(((y - 201.) / 43.) as usize)
            }
            if (511.0..547.0).contains(&y) {
                self.cities = !self.cities
            }
            if (547.0..587.0).contains(&y) {
                self.show = !self.show
            }
            if (598.0..666.0).contains(&y) {
                let i = ((x - 905.) / 69.) as usize + if y >= 632. { 4 } else { 0 };
                if i < FILTERS.len() {
                    self.formats = i;
                    self.show = true
                }
            }
            return;
        }
        if !(64.0..724.0).contains(&y) {
            return;
        }
        if (20.0..64.0).contains(&x) && (111.0..235.).contains(&y) {
            match ((y - 111.) / 41.) as i32 {
                0 => self.view.zoom_at(1., MID_X, MID_Y),
                1 => self.view.zoom_at(-1., MID_X, MID_Y),
                _ => self.home(),
            }
            return;
        }
        if self.stream.is_some() && (18.0..523.0).contains(&x) && (650.0..708.0).contains(&y) {
            self.video_toggle();
            return;
        }
        self.close_camera();
        if let Some((_, _, id)) = self
            .markers
            .iter()
            .filter(|(a, b, _)| (*a - x).hypot(*b - y) < 9.)
            .min_by_key(|(a, b, _)| ((a - x).hypot(b - y) * 100.) as u32)
        {
            let m = &self.cameras[*id];
            self.selected = format!("{} · {}", m.name, m.format.to_uppercase());
            self.stream = m.stream.clone();
            if self.stream.is_none() {
                self.problem = Some("Location only · no supported stream")
            }
            self.focus = Some((m.lat, m.lng));
        } else {
            let (lat, lng) = self.view.reverse(x, y);
            self.selected = self
                .places
                .near(lat, lng, 50.)
                .map(Place::label)
                .unwrap_or_else(|| "Map point".into());
            self.focus = Some((lat, lng))
        }
    }
    fn render(&mut self, c: &mut Canvas) {
        c.clear();
        let land = if self.view.zoom >= 3. {
            self.detail
                .get_or_insert_with(|| Polygons::read(include_str!("../../assets/detail.json")))
        } else {
            &self.earth
        };
        self.view.render(c, land);
        let mut cells = [false; 112 * 96];
        self.markers.clear();
        let mut count = 0;
        if self.show {
            for (i, cam) in self.cameras.iter().enumerate() {
                if !match FILTERS[self.formats] {
                    "all" => true,
                    "live" => matches!(cam.format, "hls" | "mjpeg"),
                    f => cam.format == f,
                } {
                    continue;
                }
                let (x, y) = self.view.point(cam.lat, cam.lng);
                if !(0.0..MAP_WIDTH).contains(&x) || !(90.0..724.0).contains(&y) {
                    continue;
                }
                count += 1;
                let cell = (y as usize / 8) * 112 + x as usize / 8;
                if cells[cell] {
                    continue;
                }
                cells[cell] = true;
                self.markers.push((x, y, i));
                c.circle(
                    x,
                    y,
                    if self.view.zoom < 3. { 1.5 } else { 2.7 },
                    if matches!(cam.format, "hls" | "mjpeg") {
                        GREEN
                    } else {
                        CYAN
                    },
                );
            }
        }
        if self.cities {
            let mut occupied: Vec<(f32, f32)> = vec![];
            for p in self.places.towns() {
                if self.view.zoom < 2. && p.population < 3_000_000 {
                    break;
                }
                if self.view.zoom < 4. && p.population < 450000 {
                    break;
                }
                let (x, y) = self.view.point(p.lat, p.lng);
                if !(18.0..795.0).contains(&x)
                    || !(104.0..673.0).contains(&y)
                    || (x < 71. && y < 242.)
                    || (self.focus.is_some() && x < 526. && y > 639.)
                    || (p.name.chars().count() > 17)
                    || self.focus.is_some_and(|(lat, lng)| {
                        let (a, b) = self.view.point(lat, lng);
                        (x - a).abs() < 13. && (y - b).abs() < 13.
                    })
                    || occupied
                        .iter()
                        .any(|(a, b)| (a - x).abs() < 121. && (b - y).abs() < 25.)
                {
                    continue;
                }
                occupied.push((x, y));
                let width = p.name.chars().count() as f32 * 7. + 9.;
                if width + x > MAP_WIDTH - 8. {
                    continue;
                }
                c.rect(x + 3., y - 10., width, 18., 0x112333);
                c.circle(x, y, 2., GOLD);
                c.text(x as i32 + 6, y as i32 + 5, 12, BG, &p.name, 120);
                c.text(x as i32 + 6, y as i32 + 4, 12, TEXT, &p.name, 120);
                if occupied.len() >= 48 {
                    break;
                }
            }
        }
        if let Some((lat, lng)) = self.focus {
            let (x, y) = self.view.point(lat, lng);
            if (0.0..MAP_WIDTH).contains(&x) && (64.0..724.0).contains(&y) {
                c.circle(x, y, 10., GOLD);
                c.circle(x, y, 8., PANEL);
                c.circle(x, y, 4., GOLD);
            }
            c.rect(18., 650., 505., 58., PANEL);
            c.rect(18., 650., 3., 58., GOLD);
            c.text(35, 674, 15, TEXT, &self.selected, 474);
            c.text(35, 696, 13, PALE, &format!("{lat:.5}°     {lng:.5}°"), 460);
        }
        if let Some(p) = &self.player {
            p.draw(c)
        }
        if self.stream.is_some() {
            c.rect(336., 678., 184., 27., LINE);
            c.text(
                347,
                697,
                13,
                GOLD,
                if self.player.is_some() {
                    "STOP VIDEO"
                } else {
                    "PLAY HLS  ·  CPU"
                },
                166,
            );
        }
        if let Some(error) = self.problem {
            c.rect(18., 612., 505., 34., BG);
            c.text(34, 635, 13, GOLD, error, 450);
        }
        for (i, label) in ["+", "−", ""].iter().enumerate() {
            let y = 111 + i as i32 * 41;
            c.rect(20., y as f32, 42., 40., PANEL);
            if i == 2 {
                let base = y as f32 + 27.;
                for (x1, y1, x2, y2) in [
                    (32., -8., 41., -16.),
                    (41., -16., 50., -8.),
                    (35., -10., 35., 0.),
                    (35., 0., 47., 0.),
                    (47., 0., 47., -10.),
                ] {
                    c.line((x1, base + y1), (x2, base + y2), GOLD);
                }
            } else {
                c.text(34, y + 27, 21, GOLD, label, 30);
            }
        }
        c.rect(0., 0., 1200., 65., BG);
        c.rect(0., 64., 1200., 1., LINE);
        c.circle(36., 32., 14., GOLD);
        c.circle(36., 32., 12., BG);
        c.circle(36., 32., 5., GOLD);
        c.line((16., 32.), (56., 32.), GOLD);
        c.text(68, 41, 24, GOLD, "O S I R I S", 205);
        c.text(240, 39, 13, PALE, "ATLAS   /   LOCAL MAP", 260);
        c.circle(932., 32., 4., GREEN);
        c.text(
            946,
            38,
            13,
            GREEN,
            if self.player.is_some() {
                "VIDEO"
            } else if self.allow_video {
                "READY"
            } else {
                "OFFLINE"
            },
            89,
        );
        c.text(1044, 38, 13, PALE, "CPU  ·  2D", 140);
        c.rect(MAP_WIDTH, 65., 314., 659., PANEL);
        c.rect(MAP_WIDTH, 65., 1., 659., LINE);
        c.text(907, 98, 12, GOLD, "PLACE SEARCH", 240);
        c.rect(905., 113., 274., 48., LINE);
        c.rect(906., 114., 272., 46., BG);
        c.text(
            919,
            143,
            15,
            if self.query.is_empty() { PALE } else { TEXT },
            if self.query.is_empty() {
                "Type a place or command"
            } else {
                &self.query
            },
            248,
        );
        c.text(
            907,
            189,
            11,
            PALE,
            if self.query.is_empty() {
                "QUICK LOCATIONS"
            } else {
                "MATCHES   /   ENTER TO GO"
            },
            260,
        );
        if self.matches.is_empty() {
            c.text(907, 236, 14, PALE, "No match in the local index", 260);
        }
        for (i, (place, label, ..)) in self.matches.iter().enumerate() {
            let y = 201 + i as i32 * 43;
            c.rect(905., y as f32, 274., 1., LINE);
            c.text(907, y + 18, 14, TEXT, place, 245);
            c.text(907, y + 35, 11, PALE, label, 245);
            c.text(1162, y + 24, 15, GOLD, "›", 16);
        }
        c.rect(905., 471., 274., 1., LINE);
        c.text(907, 501, 12, GOLD, "MAP LAYERS", 240);
        for (y, title, on) in [
            (534, "City labels".to_owned(), self.cities),
            (571, format!("Cameras  ·  {count} in view"), self.show),
        ] {
            c.text(907, y, 15, TEXT, &title, 223);
            c.rect(1140., (y - 10) as f32, 33., 9., LINE);
            c.circle(
                if on { 1167. } else { 1145. },
                (y - 6) as f32,
                7.,
                if on { CYAN } else { PALE },
            );
        }
        for (i, f) in FILTERS.iter().enumerate() {
            let x = 905 + (i % 4) as i32 * 69;
            let y = 598 + (i / 4) as i32 * 34;
            let active = self.formats == i;
            c.rect(
                x as f32,
                y as f32,
                65.,
                29.,
                if active { GOLD } else { LINE },
            );
            c.text(
                x + 6,
                y + 19,
                12,
                if active { BG } else { TEXT },
                &f.to_uppercase(),
                59,
            );
        }
        c.text(
            907,
            687,
            12,
            PALE,
            &format!("{} saved camera locations", self.cameras.len()),
            270,
        );
        c.text(907, 708, 11, PALE, "LIVE filters HLS and MJPEG links", 277);
        c.rect(0., 724., 1200., 36., BG);
        c.rect(0., 724., 1200., 1., LINE);
        c.text(
            21,
            747,
            12,
            PALE,
            "Drag to pan   ·   Scroll to zoom   ·   Home to reset   ·   Esc to clear or exit",
            539,
        );
        c.text(
            559,
            747,
            12,
            CYAN,
            &format!(
                "{:.3}°   {:.3}°    Z {:.1}",
                self.view.lat, self.view.lng, self.view.zoom
            ),
            305,
        );
        c.text(
            908,
            747,
            11,
            PALE,
            "Natural Earth    /    GeoNames  CC BY 4.0",
            277,
        );
    }
}
struct Input(Rc<RefCell<String>>);
impl InputCallback for Input {
    fn add_char(&mut self, u: u32) {
        if let Some(c) = char::from_u32(u).filter(|c| !c.is_control()) {
            self.0.borrow_mut().push(c)
        }
    }
}
fn interactive(mut model: Model, mut canvas: Canvas, smoke: bool) -> Result<(), Box<dyn Error>> {
    let mut window = Window::new("Osiris · Local map", W, H, WindowOptions::default())?;
    window.set_target_fps(24);
    let input = Rc::new(RefCell::new(String::new()));
    window.set_input_callback(Box::new(Input(input.clone())));
    let mut pixels = vec![0u32; W * H];
    let mut dirty = true;
    let mut drag: Option<(f32, f32, bool)> = None;

    let mut frames = 0;
    while window.is_open() {
        if let Some(p) = &mut model.player {
            match p.poll() {
                Ok(changed) => dirty |= changed,
                Err(e) => {
                    model.player = None;
                    model.problem = Some(e);
                    dirty = true
                }
            }
        }
        if dirty {
            model.render(&mut canvas);
            for (dst, p) in pixels.iter_mut().zip(canvas.pixels.data().chunks_exact(4)) {
                *dst = u32::from_be_bytes([0, p[0], p[1], p[2]])
            }
        }
        window.set_target_fps(if dirty { 24 } else { 8 });
        window.update_with_buffer(&pixels, W, H)?;
        if smoke {
            frames += 1;
            if frames == 3 {
                return Ok(());
            }
            model.view.pan(5., 2.);
            dirty = true;
            continue;
        }
        dirty = false;
        let mut change = false;
        for c in input.borrow_mut().drain(..) {
            if model.query.len() < 96 {
                model.query.push(c);
                change = true
            }
        }
        for key in window.get_keys_pressed(KeyRepeat::Yes) {
            match key {
                Key::Escape if model.player.is_some() => model.close_camera(),
                Key::Escape if model.query.is_empty() => return Ok(()),
                Key::Escape => {
                    model.query.clear();
                    change = true
                }
                Key::Backspace => {
                    model.query.pop();
                    change = true
                }
                Key::Enter => {
                    if change {
                        model.search();
                        change = false
                    }
                    model.submit()
                }
                Key::Home => model.home(),
                Key::Up => model.view.pan(0., -220.),
                Key::Down => model.view.pan(0., 220.),
                Key::Left => model.view.pan(-220., 0.),
                Key::Right => model.view.pan(220., 0.),
                _ => continue,
            }
            dirty = true;
        }
        if change {
            model.search();
            dirty = true
        }
        if let Some((x, y)) = window.get_mouse_pos(MouseMode::Discard) {
            if let Some((_, scroll)) = window.get_scroll_wheel() {
                if x < MAP_WIDTH && scroll != 0. {
                    model.view.zoom_at(f64::from(scroll.signum()), x, y);
                    dirty = true
                }
            }
            if window.get_mouse_down(MouseButton::Left) {
                if let Some((a, b, _)) = drag {
                    if a < MAP_WIDTH && (a - x).hypot(b - y) > 2. {
                        model.view.pan(a - x, b - y);
                        drag = Some((x, y, true));
                        dirty = true
                    }
                } else {
                    drag = Some((x, y, false))
                }
            } else if let Some((a, b, false)) = drag.take() {
                model.click(a, b);
                dirty = true
            }
        } else {
            drag = None
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut smoke = false;
    let mut video = false;
    let mut probe = None;
    let (mut path, mut file, mut font, mut query) = (None, None, None, None);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--video" => video = true,
            "--check-camera" => probe = Some(args.next().ok_or("missing camera name")?),
            "--window-test" => smoke = true,
            "--render" => path = Some(args.next().ok_or("missing PNG path")?),
            "--catalog" => file = Some(args.next().ok_or("missing catalogue")?),
            "--font" => font = Some(args.next().ok_or("missing font")?),
            "--search" => query = Some(args.next().ok_or("missing query")?),
            "--help" | "-h" => {
                println!(
                    "osiris-desktop [--catalog FILE] [--font FONT.ttf] [--search PLACE] [--render NEW.png] [--window-test] [--video] [--check-camera NAME]"
                );
                return Ok(());
            }
            _ => return Err("unknown flag".into()),
        }
    }
    let cameras = file
        .as_deref()
        .map(directory::read)
        .transpose()?
        .unwrap_or_default();
    if let Some(name) = probe {
        if !video || name.trim().is_empty() {
            return Err("Specify --video and an exact camera name".into());
        }
        let mut matches = cameras
            .iter()
            .filter(|m| m.name.eq_ignore_ascii_case(name.trim()))
            .filter_map(|m| m.stream.as_ref());
        let url = matches
            .next()
            .ok_or("Camera not found or unavailable for playback")?;
        if matches.next().is_some() {
            return Err("Multiple cameras have this name".into());
        }
        playback::check(playback::Player::start(url.clone())?)?;
        return Ok(());
    }
    let mut model = Model::new(cameras);
    model.allow_video = video;
    if let Some(q) = query {
        model.query = q;
        model.search();
        model.submit()
    }
    let mut canvas = Canvas::new(W as u32, H as u32, font.as_deref())?;
    if let Some(path) = path {
        use std::io::Write;
        model.render(&mut canvas);
        let png = canvas.pixels.encode_png()?;
        std::fs::File::create_new(path)?.write_all(&png)?;
        println!(
            "Rendered {W}x{H}, {} places, {} camera locations, centre {:.3} {:.3}",
            model.places.all.len(),
            model.cameras.len(),
            model.view.lat,
            model.view.lng
        );
        return Ok(());
    }
    interactive(model, canvas, smoke)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_requests_and_layer_buttons() {
        let mut m = Model::new(Vec::new());
        assert_eq!(m.places.all.len(), 68631);
        m.query = "Zoom into Tokyo".into();
        m.search();
        m.submit();
        assert_eq!(m.view.zoom, 8.);
        assert!((m.view.lng - 139.692).abs() < 0.001);
        m.query = "Show me only hls cameras".into();
        m.submit();
        assert_eq!(FILTERS[m.formats], "hls");
        assert!(m.show);
        m.click(1000., 570.);
        assert!(!m.show);
        m.click(919., 646.);
        assert!(m.show);
        assert_eq!(FILTERS[m.formats], "mp4");
        m.click(40., 211.);
        assert!(m.focus.is_none() && m.query.is_empty());
        assert_eq!(m.view.zoom, 0.);
    }
}
