use osiris_supervisor::pictures::*;
use serde_json::Value;
use std::{hint::black_box, io, time::Instant};
fn main() {
    let rows: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let measure = std::env::args().nth(1).unwrap() == "measure";
    let replay = || {
        let mut size = 0;
        for row in &rows {
            let name = row["provider"].as_str().unwrap();
            let id = row["id"].as_str().unwrap();
            let now = row["now"].as_u64().unwrap();
            let index = source(name, id).and_then(|_| parse(name, id, &row["input"], now));
            let reply = response(name, id, now, index.as_ref()).to_string();
            if !measure {
                println!("{reply}")
            }
            size += reply.len();
        }
        size
    };
    if !measure {
        replay();
        return;
    }
    for i in 0..15 {
        let start = Instant::now();
        let mut size = 0;
        for _ in 0..6 {
            size += black_box(replay())
        }
        if i >= 3 {
            println!("{} {size}", start.elapsed().as_secs_f64() * 1000.)
        }
    }
}
