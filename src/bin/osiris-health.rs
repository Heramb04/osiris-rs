//! Private NDJSON channel owned by the local compatibility adapter.
use osiris_supervisor::service::Monitor;
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};
const LIMIT: u64 = 512 * 1024;
fn main() -> io::Result<()> {
    let mut state = Monitor::default();
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut line = Vec::new();
    loop {
        line.clear();
        if input.by_ref().take(LIMIT).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        if line.last() != Some(&b'\n') {
            return Err(io::Error::other("oversize or truncated request"));
        }
        let reply = serde_json::from_slice::<Value>(&line)
            .map_err(|_| "invalid message")
            .and_then(|v| state.handle(&v))
            .unwrap_or_else(|e| json!({"error":e}));
        serde_json::to_writer(&mut output, &reply)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
}
