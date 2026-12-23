//! A separate cdylib built only for wasm32. Exports use scalars exclusively.
//! Export names are unique in this standalone module. No raw pointer API.
#[path = "../src/map.rs"]
mod map;
use map::{Geometry, Selection, Tile};
use std::cell::RefCell;
#[derive(Default)]
struct State {
    selection: Selection,
    picked: Vec<u32>,
    tile: Tile,
}
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}
#[unsafe(no_mangle)]
pub extern "C" fn version() -> u32 {
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn hold_ms() -> u32 {
    map::HOLD_MS
}
#[unsafe(no_mangle)]
pub extern "C" fn tick_ms() -> u32 {
    map::TICK_MS
}
#[unsafe(no_mangle)]
pub extern "C" fn minimum_zoom() -> f64 {
    map::MIN_ZOOM
}
#[unsafe(no_mangle)]
pub extern "C" fn duration(held: bool, reduced: bool) -> u32 {
    map::duration(held, reduced)
}
#[unsafe(no_mangle)]
pub extern "C" fn pan(direction: f64, held: bool, reduced: bool) -> f64 {
    map::delta(false, held, reduced, direction)
}
#[unsafe(no_mangle)]
pub extern "C" fn zoom(
    start: f64,
    direction: f64,
    min: f64,
    max: f64,
    held: bool,
    reduced: bool,
) -> f64 {
    map::zoom_target(start, direction, min, max, held, reduced)
}
#[unsafe(no_mangle)]
pub extern "C" fn reset(w: f64, h: f64) {
    STATE.with_borrow_mut(|s| {
        s.picked.clear();
        s.selection.reset(w, h)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn add(index: u32, x: f64, y: f64, video: bool) {
    STATE.with_borrow_mut(|s| s.selection.add(index, x, y, video))
}
#[unsafe(no_mangle)]
pub extern "C" fn pick() -> usize {
    STATE.with_borrow_mut(|s| {
        s.picked = s.selection.pick();
        s.picked.len()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn picked(index: usize) -> u32 {
    STATE.with_borrow(|s| s.picked.get(index).copied().unwrap_or(u32::MAX))
}
#[unsafe(no_mangle)]
pub extern "C" fn layout(x: f64, y: f64, w: f64, h: f64, width: f64, height: f64, gap: f64) -> u32 {
    let tile = Geometry { width, height, gap }.place(x, y, w, h);
    STATE.with_borrow_mut(|s| s.tile = tile);
    u32::from(tile.flipped) + 2 * u32::from(tile.anchored)
}
#[unsafe(no_mangle)]
pub extern "C" fn left() -> f64 {
    STATE.with_borrow(|s| s.tile.x)
}
#[unsafe(no_mangle)]
pub extern "C" fn top() -> f64 {
    STATE.with_borrow(|s| s.tile.y)
}
#[unsafe(no_mangle)]
pub extern "C" fn overlap(
    x: f64,
    y: f64,
    bx: f64,
    by: f64,
    width: f64,
    height: f64,
    gap: f64,
) -> bool {
    Geometry { width, height, gap }.overlap(
        Tile {
            x,
            y,
            ..Tile::default()
        },
        Tile {
            x: bx,
            y: by,
            ..Tile::default()
        },
    )
}
