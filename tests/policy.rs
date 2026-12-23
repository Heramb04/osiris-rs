use osiris_supervisor::{ChildWorker, Fault, Mode, Refusal, Sample, Supervisor, Worker};
use std::{cell::Cell, io, rc::Rc};

const COOL: Sample = Sample {
    current: [52, 55, 61],
    critical: [100, 100, 105],
};
#[derive(Default)]
struct Mock(Rc<Cell<usize>>);
impl Worker for Mock {
    fn cancel(&mut self) -> io::Result<()> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}
fn ready<W: Worker>() -> Supervisor<W> {
    let mut s = Supervisor::default();
    for t in 0..=10 {
        s.tick(t, Some(COOL)).unwrap();
    }
    s.arm().unwrap();
    s
}
fn running() -> Supervisor<Mock> {
    let mut s = ready();
    s.start(10, Mock::default).unwrap();
    s
}

#[test]
fn constructor_is_never_called_before_admission() {
    let mut s = Supervisor::<Mock>::default();
    assert_eq!(s.arm(), Err(Refusal::Cooling));
    assert_eq!(s.start(0, || panic!()), Err(Refusal::NotReady));
    for t in 0..10 {
        s.tick(t, Some(COOL)).unwrap();
    }
    assert_eq!(s.arm(), Err(Refusal::Cooling));
    s.tick(10, Some(COOL)).unwrap();
    assert_eq!(s.start(10, || panic!()), Err(Refusal::NotReady));
    s.arm().unwrap();
    assert_eq!(s.start(11, || panic!()), Err(Refusal::NotReady));
    s.start(10, Mock::default).unwrap();
    assert_eq!(s.start(10, || panic!()), Err(Refusal::Busy));
}

#[test]
fn any_hot_sensor_latches_and_cancels_once() {
    for i in 0..3 {
        let mut s = ready();
        let worker = Mock::default();
        let count = worker.0.clone();
        s.start(10, || worker).unwrap();
        let mut hot = COOL;
        hot.current[i] = hot.critical[i] - 15;
        s.tick(11, Some(hot)).unwrap();
        assert_eq!(s.mode(), Mode::Locked(Fault::Hot));
        assert!(!s.occupied());
        s.unload().unwrap();
        assert_eq!(count.get(), 1);
    }
}

#[test]
fn warnings_unload_and_require_deliberate_rearming() {
    let mut s = Supervisor::default();
    for t in 0..=10 {
        s.tick(
            t,
            Some(Sample {
                current: [75; 3],
                ..COOL
            }),
        )
        .unwrap();
    }
    s.arm().unwrap();
    s.start(10, Mock::default).unwrap();
    s.tick(
        11,
        Some(Sample {
            current: [80, 75, 75],
            ..COOL
        }),
    )
    .unwrap();
    assert_eq!(s.mode(), Mode::Warning);
    assert!(!s.occupied());
    for t in 12..=22 {
        s.tick(t, Some(COOL)).unwrap();
    }
    assert_eq!(s.mode(), Mode::Disarmed);
    assert!(!s.occupied());
}

#[test]
fn rise_rate_uses_elapsed_time() {
    let mut s = running();
    let rising = Sample {
        current: [60, 55, 61],
        ..COOL
    };
    s.tick(12, Some(rising)).unwrap();
    assert_eq!(s.mode(), Mode::Ready);
    s.tick(
        13,
        Some(Sample {
            current: [68, 55, 61],
            ..COOL
        }),
    )
    .unwrap();
    assert_eq!(s.mode(), Mode::Locked(Fault::RapidRise));
    assert!(!s.occupied());
}

#[test]
fn gaps_repeats_and_backwards_time_cancel_the_job() {
    for t in [9, 10, 13, u64::MAX] {
        let mut s = running();
        s.tick(t, Some(COOL)).unwrap();
        assert_eq!(s.mode(), Mode::Locked(Fault::Stale));
        assert!(!s.occupied());
    }
}
#[test]
fn invalid_telemetry_and_changed_limits_block_work() {
    for (reading, fault) in [
        (None, Fault::Missing),
        (
            Some(Sample {
                current: [i16::MIN; 3],
                ..COOL
            }),
            Fault::Invalid,
        ),
        (
            Some(Sample {
                critical: [0; 3],
                ..COOL
            }),
            Fault::Invalid,
        ),
        (
            Some(Sample {
                critical: [100, 100, 110],
                ..COOL
            }),
            Fault::ChangedLimits,
        ),
    ] {
        let mut s = running();
        s.tick(11, reading).unwrap();
        assert_eq!(s.mode(), Mode::Locked(fault));
        assert!(!s.occupied());
    }
}

#[test]
fn interrupted_cooling_restarts_the_timer() {
    let mut s = running();
    s.suspend().unwrap();
    assert_eq!(s.mode(), Mode::Locked(Fault::Suspend));
    assert!(!s.occupied());
    for t in 11..=19 {
        s.tick(t, Some(COOL)).unwrap();
    }
    s.tick(20, None).unwrap();
    for t in 21..=30 {
        s.tick(t, Some(COOL)).unwrap();
    }
    assert_eq!(s.acknowledge(), Err(Refusal::Cooling));
    s.tick(31, Some(COOL)).unwrap();
    assert_eq!(s.arm(), Err(Refusal::NeedsAcknowledgement));
    s.acknowledge().unwrap();
    assert_eq!(s.mode(), Mode::Disarmed);
    s.arm().unwrap();
    assert!(!s.occupied());
}

#[test]
fn only_activity_renews_the_45_second_lease() {
    let mut s = running();
    for t in 11..=20 {
        s.tick(t, Some(COOL)).unwrap();
    }
    s.activity(20).unwrap();
    for t in 21..=64 {
        s.tick(t, Some(COOL)).unwrap();
    }
    assert!(s.occupied());
    assert_eq!(s.activity(63), Err(Refusal::NotReady));
    s.tick(65, Some(COOL)).unwrap();
    assert!(!s.occupied());
    assert_eq!(s.mode(), Mode::Ready);
}

#[test]
fn stop_latches_but_unload_does_not() {
    let mut s = running();
    s.unload().unwrap();
    s.start(10, Mock::default).unwrap();
    s.stop().unwrap();
    assert_eq!(s.mode(), Mode::Locked(Fault::Manual));
    assert!(!s.occupied());
}

#[test]
fn dropping_supervisor_cancels_live_worker() {
    let worker = Mock::default();
    let count = worker.0.clone();
    {
        let mut s = ready();
        s.start(10, || worker).unwrap();
    }
    assert_eq!(count.get(), 1);
}

#[test]
fn failed_cancellation_retains_exclusivity_until_cleanup() {
    struct Retry(bool);
    impl Worker for Retry {
        fn cancel(&mut self) -> io::Result<()> {
            if self.0 {
                Ok(())
            } else {
                self.0 = true;
                Err(io::Error::other("busy"))
            }
        }
    }
    let mut s = ready();
    s.start(10, || Retry(false)).unwrap();
    assert!(s.unload().is_err());
    assert!(s.occupied());
    assert_eq!(s.mode(), Mode::Locked(Fault::Manual));
    assert_eq!(s.acknowledge(), Err(Refusal::Busy));
    s.tick(11, Some(COOL)).unwrap();
    assert!(!s.occupied());
    assert_eq!(s.arm(), Err(Refusal::NeedsAcknowledgement));
}

#[cfg(target_os = "linux")]
#[test]
fn fault_reaps_our_child_and_leaves_an_unrelated_child_running() {
    use std::process::Command;
    let sleeper = || ChildWorker::new(Command::new("sleep").arg("15").spawn().unwrap());
    let other = sleeper();
    let mut s = ready();
    let mut pid = 0;
    s.start(10, || {
        let worker = sleeper();
        pid = worker.id();
        worker
    })
    .unwrap();
    let alive = |id| std::path::Path::new(&format!("/proc/{id}")).exists();
    assert!(alive(pid));
    s.tick(11, None).unwrap();
    assert!(!alive(pid));
    assert!(alive(other.id()));
}
