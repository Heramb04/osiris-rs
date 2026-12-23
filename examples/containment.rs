//! Disposable cgroup v2 proof. Only runs a fixed copy of this program and a sleeper.
use osiris_supervisor::ChildWorker;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const MEMORY: &str = "67108864";
const TASKS: &str = "8";
fn group(raw: &str) -> io::Result<PathBuf> {
    let path = raw
        .lines()
        .find_map(|s| s.strip_prefix("0::/"))
        .ok_or_else(|| io::Error::other("requires unified cgroup v2"))?;
    if path.is_empty()
        || !Path::new(path)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return Err(io::Error::other("unexpected group path"));
    }
    Ok(Path::new("/sys/fs/cgroup").join(path))
}

fn quota(raw: &str) -> bool {
    let mut fields = raw.split_whitespace();
    let q = fields.next().and_then(|v| v.parse::<u64>().ok());
    let p = fields.next().and_then(|v| v.parse::<u64>().ok());
    matches!((q,p),(Some(n),Some(period)) if period>0 && n.checked_mul(4)==Some(period))
        && fields.next().is_none()
}

fn helper(unit: &str) -> io::Result<()> {
    let directory = group(&fs::read_to_string("/proc/self/cgroup")?)?;
    if directory.file_name() != Some(unit.as_ref())
        || !unit.starts_with("osiris-probe-")
        || fs::read_to_string(directory.join("memory.max"))?.trim() != MEMORY
        || fs::read_to_string(directory.join("pids.max"))?.trim() != TASKS
        || !quota(&fs::read_to_string(directory.join("cpu.max"))?)
    {
        return Err(io::Error::other(
            "refused to spawn outside the requested limits",
        ));
    }
    let sleeper = ChildWorker::new(
        Command::new("/usr/bin/sleep")
            .arg("15")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let id = sleeper.id();
    if group(&fs::read_to_string(format!("/proc/{id}/cgroup"))?)? != directory {
        return Err(io::Error::other("child escaped its test group"));
    }
    println!("{id}");
    io::stdout().flush()?;
    // Skip Rust destructors to exercise external cleanup when the owner disappears.
    process::exit(0)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [op, unit] if op == "--inside" => return helper(unit),
        [] => {}
        _ => return Err(io::Error::other("no arguments expected")),
    }
    let started = Instant::now();
    let unit = format!("osiris-probe-{}.service", process::id());
    let output = Command::new("systemd-run")
        .args([
            "--user",
            "--quiet",
            "--pipe",
            "--wait",
            "--collect",
            "--unit",
            &unit,
            "--property=Type=exec",
            "--property=ExitType=main",
            "--property=KillMode=control-group",
            "--property=CPUQuota=25%",
            "--property=MemoryMax=64M",
            "--property=TasksMax=8",
            "--property=RuntimeMaxSec=8s",
            "--property=TimeoutStopSec=1s",
            "--property=NoNewPrivileges=yes",
            "--",
        ])
        .arg(env::current_exe()?)
        .args(["--inside", &unit])
        .stdin(Stdio::null())
        .output()?;
    if !output.status.success() {
        io::stderr().write_all(&output.stderr)?;
        return Err(io::Error::other("transient probe failed"));
    }
    let pid = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u32>()
        .map_err(|_| io::Error::other("invalid helper result"))?;
    let path = PathBuf::from(format!("/proc/{pid}"));
    let deadline = Instant::now() + Duration::from_secs(2);
    while path.try_exists()? && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    // A self-expired sleeper would give a false positive.
    if path.try_exists()? || started.elapsed() >= Duration::from_secs(12) {
        return Err(io::Error::other(
            "could not prove cleanup before natural exit",
        ));
    }
    println!(
        "PASS memory=64MiB cpu=25% tasks=8 child_reaped=true elapsed_ms={}",
        started.elapsed().as_millis()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_a_quarter_core() {
        assert!(quota("25000 100000\n"));
        assert!(quota("5000 20000"));
        for bad in [
            "max 100000",
            "0 0",
            "50000 100000",
            "25000 100000 extra",
            "18446744073709551615 20",
            "garbage",
        ] {
            assert!(!quota(bad));
        }
    }
    #[test]
    fn requires_a_unified_group_below_the_cgroup_root() {
        assert_eq!(
            group("0::/user.slice/probe.service\n").unwrap(),
            Path::new("/sys/fs/cgroup/user.slice/probe.service")
        );
        for bad in ["1:cpu:/x", "0::/", "0::/../other", "0:://tmp"] {
            assert!(group(bad).is_err());
        }
    }
}
