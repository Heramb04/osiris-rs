//! Linux AMDGPU read-only telemetry. Never guess a card index or a thermal limit.
use crate::{Fault, Sample, Supervisor, Worker};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Blocked {
    BadAddress,
    NotActive,
    WrongDevice,
    Missing,
    Invalid,
    DeviceChanged,
    SlowRead,
}

fn read(path: impl AsRef<Path>) -> Result<String, Blocked> {
    fs::read_to_string(path)
        .map(|v| v.trim().to_owned())
        .map_err(|_| Blocked::Missing)
}

fn address(input: &str) -> Result<String, Blocked> {
    let bytes = input.as_bytes();
    if bytes.len() != 12
        || bytes[4] != b':'
        || bytes[7] != b':'
        || bytes[10] != b'.'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 4 | 7 | 10) || c.is_ascii_hexdigit())
        || !matches!(bytes[8], b'0' | b'1')
        || !matches!(bytes[11], b'0'..=b'7')
    {
        return Err(Blocked::BadAddress);
    }
    Ok(input.to_ascii_lowercase())
}

fn active(device: &Path) -> Result<(), Blocked> {
    if read(device.join("power/runtime_status"))? != "active" {
        return Err(Blocked::NotActive);
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct Identity {
    device: u64,
    monitor: u64,
    model: String,
    directory: PathBuf,
}

fn identify(device: &Path) -> Result<Identity, Blocked> {
    active(device)?;
    let driver = fs::read_link(device.join("driver")).map_err(|_| Blocked::WrongDevice)?;
    if driver.file_name() != Some("amdgpu".as_ref()) || read(device.join("vendor"))? != "0x1002" {
        return Err(Blocked::WrongDevice);
    }
    let mut selected = None;
    for entry in fs::read_dir(device.join("hwmon")).map_err(|_| Blocked::Missing)? {
        let dir = entry.map_err(|_| Blocked::Missing)?.path();
        if read(dir.join("name"))? != "amdgpu" {
            continue;
        }
        if selected.is_some()
            || fs::canonicalize(dir.join("device")).map_err(|_| Blocked::Missing)?
                != fs::canonicalize(device).map_err(|_| Blocked::Missing)?
        {
            return Err(Blocked::WrongDevice);
        }
        selected = Some(dir);
    }
    let dir = selected.ok_or(Blocked::Missing)?;
    let inode = |p: &Path| {
        fs::metadata(p)
            .map(|m| m.ino())
            .map_err(|_| Blocked::Missing)
    };
    Ok(Identity {
        device: inode(device)?,
        monitor: inode(&dir)?,
        model: read(device.join("device"))?,
        directory: dir,
    })
}

fn milli(path: PathBuf, lower: i32, upper: i32) -> Result<i32, Blocked> {
    let value = read(path)?.parse::<i32>().map_err(|_| Blocked::Invalid)?;
    if !(lower..=upper).contains(&value) {
        return Err(Blocked::Invalid);
    }
    Ok(value)
}

fn temperatures(dir: &Path) -> Result<Sample, Blocked> {
    let mut seen = [false; 3];
    let mut sample = Sample {
        current: [0; 3],
        critical: [0; 3],
    };
    for n in 1..=3 {
        let file = |kind: &str| dir.join(format!("temp{n}_{kind}"));
        let index = match read(file("label"))?.as_str() {
            "edge" => 0,
            "junction" => 1,
            "mem" => 2,
            _ => return Err(Blocked::Invalid),
        };
        if seen[index] {
            return Err(Blocked::Invalid);
        }
        seen[index] = true;
        // Round toward *less* headroom. Do not substitute a generic critical limit.
        sample.current[index] =
            ((milli(file("input"), -20_000, 160_000)? + 999).div_euclid(1000)) as i16;
        sample.critical[index] = (milli(file("crit"), 50_000, 130_000)? / 1000) as i16;
    }
    Ok(sample)
}

/// Bound to an explicit domain:bus:slot.function for the lifetime of the sampler.
/// A rebind requires constructing a new sampler. No control files are written.
pub struct AmdReader {
    device: PathBuf,
    bound: Option<Identity>,
}

impl AmdReader {
    pub fn new(pci: &str) -> Result<Self, Blocked> {
        Self::at(Path::new("/sys/bus/pci/devices"), pci)
    }
    fn at(base: &Path, pci: &str) -> Result<Self, Blocked> {
        Ok(Self {
            device: base.join(address(pci)?),
            bound: None,
        })
    }
    pub fn sample(&mut self) -> Result<Sample, Blocked> {
        let start = Instant::now();
        let identity = identify(&self.device)?;
        if self
            .bound
            .as_ref()
            .is_some_and(|expected| expected != &identity)
        {
            return Err(Blocked::DeviceChanged);
        }
        active(&self.device)?;
        let sample = temperatures(&identity.directory)?;
        if identify(&self.device)? != identity {
            return Err(Blocked::DeviceChanged);
        }
        if start.elapsed() >= Duration::from_secs(1) {
            return Err(Blocked::SlowRead);
        }
        self.bound = Some(identity);
        Ok(sample)
    }

    /// On error always trip the policy before returning a diagnostic to the caller.
    /// Cancellation errors propagate independently of sensor errors.
    pub fn update<W: Worker>(
        &mut self,
        now: u64,
        policy: &mut Supervisor<W>,
    ) -> io::Result<Result<Sample, Blocked>> {
        let result = self.sample();
        match result {
            Ok(s) => policy.tick(now, Some(s))?,
            Err(Blocked::NotActive) => policy.suspend()?,
            Err(Blocked::SlowRead) => policy.trip(Fault::Stale)?,
            Err(Blocked::Missing) => policy.tick(now, None)?,
            Err(_) => policy.trip(Fault::Invalid)?,
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mode;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicUsize, Ordering};
    const PCI: &str = "0000:01:00.0";
    static SERIAL: AtomicUsize = AtomicUsize::new(0);
    struct Tree(PathBuf);
    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    impl Tree {
        fn make() -> Self {
            let root = std::env::temp_dir().join(format!(
                "osiris-synthetic-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let tree = Self(root);
            let d = tree.0.join(PCI);
            let m = tree.monitor();
            fs::create_dir_all(d.join("power")).unwrap();
            fs::create_dir_all(&m).unwrap();
            fs::write(d.join("power/runtime_status"), "active\n").unwrap();
            fs::write(d.join("vendor"), "0x1002").unwrap();
            fs::write(d.join("device"), "0x1234").unwrap();
            symlink("/drivers/amdgpu", d.join("driver")).unwrap();
            symlink(&d, m.join("device")).unwrap();
            fs::write(m.join("name"), "amdgpu").unwrap();
            for (i, label) in ["mem", "edge", "junction"].iter().enumerate() {
                let n = i + 1;
                for (key, value) in [("label", *label), ("input", "55000"), ("crit", "100999")] {
                    fs::write(m.join(format!("temp{n}_{key}")), value).unwrap();
                }
            }
            tree
        }
        fn monitor(&self) -> PathBuf {
            self.0.join(PCI).join("hwmon/hwmon42")
        }
        fn reader(&self) -> AmdReader {
            AmdReader::at(&self.0, PCI).unwrap()
        }
    }
    #[test]
    fn validates_bdf_before_access() {
        for bad in [
            "",
            "../etc",
            "0000:01:20.0",
            "0000:01:00.8",
            "0000:0g:00.0",
            "0000:01:00.0/../",
        ] {
            assert!(matches!(AmdReader::new(bad), Err(Blocked::BadAddress)));
        }
        assert_eq!(address("ABCD:EF:1F.7").unwrap(), "abcd:ef:1f.7");
    }
    #[test]
    fn labels_and_conservative_rounding() {
        let tree = Tree::make();
        fs::write(tree.monitor().join("temp1_input"), "60001").unwrap();
        fs::write(tree.monitor().join("temp2_input"), "-1001").unwrap();
        let s = tree.reader().sample().unwrap();
        assert_eq!(s.current, [-1, 55, 61]);
        assert_eq!(s.critical, [100; 3]);
    }
    #[test]
    fn inactive_check_precedes_sensor_search() {
        let tree = Tree::make();
        fs::remove_dir_all(tree.monitor()).unwrap();
        for status in ["suspended", "suspending", "resuming", "unsupported"] {
            fs::write(tree.0.join(PCI).join("power/runtime_status"), status).unwrap();
            assert_eq!(tree.reader().sample(), Err(Blocked::NotActive));
        }
    }
    #[test]
    fn rejects_malformed_or_ambiguous_readings() {
        for (file, value) in [
            ("temp1_input", "N/A"),
            ("temp2_input", "99999999"),
            ("temp2_crit", "100"),
            ("temp2_label", "mem"),
            ("temp3_label", "cpu"),
        ] {
            let tree = Tree::make();
            fs::write(tree.monitor().join(file), value).unwrap();
            assert_eq!(tree.reader().sample(), Err(Blocked::Invalid));
        }
    }
    #[test]
    fn rejects_rebinding_and_foreign_drivers() {
        let tree = Tree::make();
        let mut reader = tree.reader();
        reader.sample().unwrap();
        fs::rename(tree.monitor(), tree.monitor().with_file_name("hwmon5")).unwrap();
        assert_eq!(reader.sample(), Err(Blocked::DeviceChanged));
        fs::write(tree.0.join(PCI).join("vendor"), "0x1234").unwrap();
        assert_eq!(reader.sample(), Err(Blocked::WrongDevice));
    }
    struct Dummy;
    impl Worker for Dummy {
        fn cancel(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn failed_reads_lock_and_cancel_workers() {
        for fault in [
            Fault::Missing,
            Fault::Suspend,
            Fault::Hot,
            Fault::ChangedLimits,
            Fault::Invalid,
        ] {
            let tree = Tree::make();
            let mut reader = tree.reader();
            let mut supervisor = Supervisor::default();
            for now in 0..=10 {
                reader.update(now, &mut supervisor).unwrap().unwrap();
            }
            supervisor.arm().unwrap();
            supervisor.start(10, || Dummy).unwrap();
            match fault {
                Fault::Missing => fs::remove_file(tree.monitor().join("temp1_crit")).unwrap(),
                Fault::Suspend => {
                    fs::write(tree.0.join(PCI).join("power/runtime_status"), "suspended").unwrap()
                }
                Fault::Hot => fs::write(tree.monitor().join("temp3_input"), "84001").unwrap(),
                Fault::ChangedLimits => {
                    fs::write(tree.monitor().join("temp2_crit"), "99000").unwrap()
                }
                Fault::Invalid => fs::write(tree.monitor().join("temp3_label"), "other").unwrap(),
                _ => unreachable!(),
            }
            let _reading = reader.update(11, &mut supervisor).unwrap();
            assert_eq!(supervisor.mode(), Mode::Locked(fault));
            assert!(!supervisor.occupied());
        }
    }
}
