//! Offline projection of the shared fixture into typed, validated observations.
use osiris_supervisor::health::{Feed, Observation, classify};
use std::{env, fs, hint::black_box, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let raw = fs::read_to_string(args.next().ok_or("expected fixture")?)?;
    let mut rows = vec![];
    for line in raw.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let fields = line.split('|').collect::<Vec<_>>();
        let [id, n, source, age, tags, kp, regions, pending] = fields.as_slice() else {
            return Err("expected eight fields".into());
        };
        let has = |tag| tags.split(',').any(|s| s == tag);
        let count = if n.is_empty() {
            None
        } else {
            u64::try_from(n.parse::<i64>()?).ok()
        };
        let obs = Observation {
            source,
            count,
            age_ms: if age.is_empty() {
                None
            } else {
                Some(age.parse()?)
            },
            invalid: has("invalid"),
            error: has("error"),
            stale: has("stale"),
            degraded: has("degraded"),
            index_ready: has("ready"),
            kp: if has("available") && !kp.is_empty() {
                Some(kp.parse()?)
            } else {
                None
            },
            regions: (!regions.is_empty()).then(|| regions.split(',').count()),
            pending: (!regions.is_empty())
                .then(|| pending.split(',').filter(|s| !s.is_empty()).collect()),
            configured: has("configured"),
            headlines: has("headlines"),
        };
        rows.push((*id, Feed::parse(id).ok_or("invalid feed")?, obs));
    }
    if args.next().as_deref() == Some("audit") {
        for (id, feed, obs) in rows {
            let result = classify(feed, &obs);
            println!("{}|{}|{}", id, result.state.name(), result.detail);
        }
        return Ok(());
    }
    for i in 0..13 {
        let start = Instant::now();
        let mut sum = 0;
        for _ in 0..100 {
            for (_, feed, obs) in black_box(&rows) {
                let result = black_box(classify(*feed, obs));
                sum += result.state.name().len() + result.detail.encode_utf16().count();
            }
        }
        let elapsed = start.elapsed();
        if i >= 3 {
            println!("{},{}", elapsed.as_secs_f64() * 1000., sum);
        }
    }
    Ok(())
}
