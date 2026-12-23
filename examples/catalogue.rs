//! Synthetic benchmark harness. Run via bench/measure.py.
use osiris_supervisor::catalogue::{Camera, Format, Point, counts, select};
use std::{
    env, fs,
    hint::black_box,
    io::{self, Write},
    time::Instant,
};

fn parse(id: usize, line: &str) -> Option<Camera<'_>> {
    let mut fields = line.split('\t');
    let kind = fields.next()?.trim_end_matches('\r');
    let flags = fields.next()?;
    let location = Point::new(fields.next()?.parse().ok()?, fields.next()?.parse().ok()?)?;
    if fields.next().is_some() {
        return None;
    }
    Some(Camera {
        id,
        kind: (!kind.is_empty()).then_some(kind),
        feed: flags.contains('f'),
        stream: flags.contains('s'),
        external: flags.contains('e'),
        location,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let input = fs::read_to_string(args.next().ok_or("expected fixture")?)?;
    let rows = input
        .lines()
        .enumerate()
        .map(|(i, line)| parse(i, line).ok_or("invalid row"))
        .collect::<Result<Vec<_>, _>>()?;
    let origin = Point::new(139.6917, 35.6895).unwrap();
    let mode = args.next().ok_or("expected mode")?;
    if mode == "audit" {
        let selection = select(&rows, &Format::LIVE);
        let mut ids = selection.iter().map(|r| r.id).peekable();
        let mut out = io::BufWriter::new(io::stdout().lock());
        for r in &rows {
            let selected = ids.next_if_eq(&r.id).is_some();
            writeln!(
                out,
                "{}\t{}\t{}\t{}",
                r.id,
                r.format().name(),
                u8::from(selected),
                origin.distance_km(r.location)
            )?;
        }
        out.flush()?;
        assert!(ids.next().is_none());
        return Ok(());
    }
    if mode != "measure" {
        return Err("invalid mode".into());
    }
    let warm = args.next().ok_or("warmups")?.parse::<usize>()?;
    let samples = args.next().ok_or("samples")?.parse::<usize>()?;
    for i in 0..warm.checked_add(samples).ok_or("too many iterations")? {
        let start = Instant::now();
        let count = black_box(counts(black_box(&rows)));
        let after_count = Instant::now();
        let selected = black_box(select(black_box(&rows), black_box(&Format::LIVE)));
        let after_filter = Instant::now();
        let km = black_box(
            black_box(&rows)
                .iter()
                .map(|r| origin.distance_km(r.location))
                .sum::<f64>(),
        );
        let end = Instant::now();
        let sum = black_box(selected.iter().map(|r| r.id as u64).sum::<u64>());
        if i >= warm {
            let [a, b, c, d] = [
                after_count - start,
                after_filter - after_count,
                end - after_filter,
                end - start,
            ]
            .map(|t| t.as_secs_f64() * 1000.);
            let [h, m, v, j, f] = count;
            println!(
                "{a},{b},{c},{d},{h},{m},{v},{j},{f},{},{},{}",
                selected.len(),
                sum,
                km.round() as u64
            );
        }
    }
    Ok(())
}
