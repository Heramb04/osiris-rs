//! Replay deterministic input. Production logic lives in the library.
use osiris_supervisor::video::{Detection, LABELS, Source, Step, Tracker, Watch};
use std::{
    hint::black_box,
    io::{self, BufRead},
    time::Instant,
};

fn csv<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
fn track(rows: &[(f64, Vec<Detection>)], print: bool) -> u64 {
    let mut tracker = Tracker::default();
    let mut signature = 0;
    for (at, boxes) in rows {
        if *at == 0. {
            tracker = Tracker::default()
        }
        let update = tracker.update(boxes, *at);
        let tally = black_box(tracker.tally());
        let totals = [tally.vehicles, tally.people, tally.moving, tally.standing];
        signature +=
            totals.iter().sum::<u64>() + (update.fresh.len() + update.numbers.len()) as u64;
        if print {
            println!(
                "{}|{}|{}",
                csv(update.numbers.into_iter().map(Option::unwrap_or_default)),
                csv(update.fresh),
                csv(totals.into_iter().chain(tally.counts))
            );
        }
    }
    signature
}
fn playback() {
    let mut cases = Vec::new();
    for (name, source, seconds, delay, stall) in [
        ("snapshot", Source::Video, 0., 40, false),
        ("watch", Source::Video, 3., 40, false),
        ("slow", Source::Video, 3., 410, false),
        ("stalled", Source::Video, 3., 40, true),
        ("still", Source::Still, 10., 40, false),
    ] {
        let mut watch = Watch::new(source, seconds);
        let mut now = 0;
        let mut samples = Vec::new();
        let mut held = None;
        let index = |t: u64| if stall { 0 } else { t / 40 };
        for _ in 0..1000 {
            let frame = index(now);
            match watch.poll(now, frame * 40000) {
                Step::Done => break,
                Step::Wait(ms) => now += ms,
                Step::Sample { tiles } => {
                    samples.push(format!("[{now},{frame},{tiles}]"));
                    held = Some(frame);
                    now += delay;
                    watch.complete(now);
                }
            }
        }
        let mode = if seconds > 0. { "watch" } else { "frame" };
        cases.push(format!(r#""{name}":{{"samples":[{}],"held":"blob:fixture-{}","status":"done","mode":"{mode}","elapsed_ms":{now},"decoded":{}}}"#,
            samples.join(","),held.unwrap(),index(now+1000)));
    }
    println!("{{{}}}", cases.join(","));
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "playback" {
        return playback();
    }
    let rows: Vec<_> = io::stdin()
        .lock()
        .lines()
        .map(|line| {
            let line = line.unwrap();
            let row: Vec<f64> = line
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect();
            assert_eq!((row.len() - 1) % 6, 0);
            (
                row[0],
                row[1..]
                    .chunks_exact(6)
                    .map(|d| Detection {
                        label: LABELS[d[0] as usize],
                        score: d[1] / 100.,
                        rect: d[2..].try_into().unwrap(),
                    })
                    .collect(),
            )
        })
        .collect();
    if mode == "audit" {
        track(&rows, true);
        return;
    }
    assert_eq!(mode, "measure");
    for i in 0..15 {
        let start = Instant::now();
        let signature = black_box(track(black_box(&rows), false));
        let ms = start.elapsed().as_secs_f64() * 1000.;
        if i >= 3 {
            println!("{ms} {signature}")
        }
    }
}
