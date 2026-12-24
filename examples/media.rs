use osiris_supervisor::media::preview;
use serde_json::Value;
use std::{fmt::Write, hint::black_box, io, time::Instant};
fn main() {
    let data: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let inputs: Vec<_> = data
        .iter()
        .map(|v| {
            (
                v["stream_type"].as_str(),
                v["feed_url"].as_str(),
                v["stream_url"].as_str(),
            )
        })
        .collect();
    let replay = || {
        let mut out = String::with_capacity(inputs.len() * 40);
        out.push('[');
        for (i, &(kind, feed, stream)) in inputs.iter().enumerate() {
            if i > 0 {
                out.push(',')
            }
            if let Some(m) = preview(kind, feed, stream) {
                write!(
                    out,
                    r#"{{"kind":"{}","url":{},"video":{},"refresh":{}}}"#,
                    m.kind,
                    serde_json::to_string(m.url).unwrap(),
                    m.video,
                    m.refresh
                )
                .unwrap()
            } else {
                out.push_str("null")
            }
        }
        out.push(']');
        out
    };
    if std::env::args().nth(1).unwrap() == "audit" {
        println!("{}", replay());
        return;
    }
    for i in -5..20 {
        let start = Instant::now();
        let mut n = 0;
        for _ in 0..100 {
            n += black_box(replay()).len()
        }
        if i >= 0 {
            println!("{} {n}", start.elapsed().as_secs_f64() * 1000.)
        }
    }
}
