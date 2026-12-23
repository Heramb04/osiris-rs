//! One explicit read. No model, worker, renderer or control writes.
#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    use osiris_supervisor::telemetry::AmdReader;
    use std::process::ExitCode;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [pci] = args.as_slice() else {
        eprintln!("usage: telemetry <domain:bus:slot.function>");
        return ExitCode::FAILURE;
    };
    match AmdReader::new(pci).and_then(|mut reader| reader.sample()) {
        Ok(sample) => {
            println!("Read-only sample. Acceleration remains disabled.");
            for (i, label) in ["edge", "junction", "memory"].iter().enumerate() {
                println!(
                    "{label}: {} C, critical {} C, margin {} C",
                    sample.current[i],
                    sample.critical[i],
                    sample.critical[i] - sample.current[i]
                );
            }
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("Telemetry blocked ({reason:?}). Acceleration remains disabled.");
            ExitCode::FAILURE
        }
    }
}
#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("AMDGPU telemetry requires Linux.");
    std::process::ExitCode::FAILURE
}
