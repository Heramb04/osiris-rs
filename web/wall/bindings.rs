//! Standalone scalar exports. All symbols belong to this cdylib. No pointer interface.
#[path = "../../src/wall.rs"]
mod wall;
use std::cell::RefCell;
use wall::{Passage, Reading, Totals};
thread_local! {static TOTALS:RefCell<Totals>=RefCell::new(Totals::default());}
#[unsafe(no_mangle)]
pub extern "C" fn version() -> usize {
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn capacity() -> usize {
    wall::MAX
}
#[unsafe(no_mangle)]
pub extern "C" fn admit(n: usize, wanted: u8, fresh: usize, evict: bool) -> usize {
    wall::plan(n, wanted, fresh, evict).map_or(0, |p| (p.admit << 8) | usize::from(p.retain))
}
#[unsafe(no_mangle)]
pub extern "C" fn grid(n: usize) -> usize {
    let (side, rows) = wall::spotlight(n);
    wall::columns(n) | (side << 4) | (rows << 8)
}
#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    TOTALS.with_borrow_mut(|t| *t = Totals::default())
}
#[unsafe(no_mangle)]
pub extern "C" fn add(
    i: usize,
    working: bool,
    ready: bool,
    vehicles: f64,
    people: f64,
    watch: bool,
    v: f64,
    p: f64,
    m: f64,
    s: f64,
) {
    let passing = watch.then_some(Passage {
        vehicles: v as u64,
        people: p as u64,
        moving: m as u64,
        standing: s as u64,
    });
    let reading = ready.then_some(Reading {
        vehicles: vehicles as u64,
        people: people as u64,
        passing,
    });
    TOTALS.with_borrow_mut(|t| t.add(i, working, reading));
}
#[unsafe(no_mangle)]
pub extern "C" fn total(k: u8) -> f64 {
    TOTALS.with_borrow(|t| match k {
        0 => t.analysed as f64,
        1 => t.working as f64,
        2 => t.vehicles as f64,
        3 => t.people as f64,
        4 => t.streams as f64,
        5 => t.passing.vehicles as f64,
        6 => t.passing.people as f64,
        7 => t.passing.moving as f64,
        8 => t.passing.standing as f64,
        9 => t.busiest.map_or(-1., |(i, _)| i as f64),
        10 => t.busiest.map_or(0., |(_, n)| n as f64),
        _ => f64::NAN,
    })
}
