use osiris_supervisor::providers::Routes;
use serde_json::Value;
use std::{hint::black_box, io, time::Instant};
fn main() {
    let rows: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let measure = std::env::args().nth(1).unwrap() == "measure";
    let mut api = Routes::default();
    let mut run = || {
        let mut size = 0;
        for r in &rows {
            let out = api.get(
                r["route"].as_str().unwrap(),
                &r["sources"],
                r["now"].as_u64().unwrap(),
                12,
            );
            let line = serde_json::to_string(&out).unwrap();
            size += line.len();
            if !measure {
                println!("{line}")
            }
        }
        size
    };
    if !measure {
        run();
        return;
    }
    for i in 0..19 {
        let start = Instant::now();
        let mut bytes = 0;
        for _ in 0..20 {
            bytes += black_box(run());
        }
        if i >= 4 {
            println!("{} {bytes}", start.elapsed().as_secs_f64() * 1000.)
        }
    }
}
