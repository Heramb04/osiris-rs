//! Replay only. No sensor access, subprocesses or AI models.
use osiris_supervisor::{Sample, Supervisor, Worker};
use std::io::{self, BufRead};
use std::process::ExitCode;

struct Simulated;
impl Worker for Simulated {
    fn cancel(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn replay(input: impl BufRead) -> Result<(), String> {
    let mut supervisor = Supervisor::<Simulated>::default();
    let mut count = 0;
    for (index, line) in input.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split_whitespace().collect();
        let bad = || format!("line {} has an invalid sample or command", index + 1);
        let [time, edge, junction, memory, action] = fields.as_slice() else {
            return Err(bad());
        };
        let now = time.parse::<u64>().map_err(|_| bad())?;
        let temps = [*edge, *junction, *memory];
        let sample = if temps.contains(&"-") {
            None
        } else {
            let [a, b, c] = temps.map(|v| v.parse::<i16>());
            Some(Sample {
                current: [
                    a.map_err(|_| bad())?,
                    b.map_err(|_| bad())?,
                    c.map_err(|_| bad())?,
                ],
                critical: [100, 100, 105],
            })
        };
        let convert = |e: io::Error| e.to_string();
        supervisor.tick(now, sample).map_err(convert)?;
        let result = match *action {
            "-" => Ok(()),
            "arm" => supervisor.arm(),
            "start" => supervisor.start(now, || Simulated),
            "activity" => supervisor.activity(now),
            "ack" => supervisor.acknowledge(),
            "suspend" => {
                supervisor.suspend().map_err(convert)?;
                Ok(())
            }
            "stop" => {
                supervisor.stop().map_err(convert)?;
                Ok(())
            }
            "unload" => {
                supervisor.unload().map_err(convert)?;
                Ok(())
            }
            _ => return Err(bad()),
        };
        count += 1;
        let outcome = match result {
            Ok(()) => "ok".into(),
            Err(r) => format!("denied({r:?})"),
        };
        println!(
            "{now:>3}s {:?} worker={} {action} {outcome}",
            supervisor.mode(),
            supervisor.occupied()
        );
    }
    if count == 0 {
        return Err("no samples supplied".into());
    }
    Ok(())
}
fn main() -> ExitCode {
    match replay(io::stdin().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
