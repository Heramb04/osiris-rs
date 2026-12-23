use osiris_supervisor::live::{Frame, Live, Status};
use osiris_supervisor::video::{Detection, Label, Source, Step, Tracker, Watch, source_of};

fn frame(now: u64) -> Frame {
    Frame {
        now_ms: now,
        media_ms: now,
        stream: 1,
        visible: true,
        playing: true,
    }
}
fn live() -> Live {
    Live::start(Source::Video, false, 4).unwrap()
}
fn car(x: f64) -> Detection {
    Detection {
        label: Label::Car,
        score: 0.9,
        rect: [x, 20., 12., 6.],
    }
}
#[test]
fn sources_and_controls_preserve_frame_only_cameras() {
    for (format, feed, stream, expected) in [
        ("", true, false, Some(Source::Still)),
        ("mp4", true, true, Some(Source::Still)),
        ("mp4", false, true, None),
        ("hls", true, false, None),
        ("hls", false, true, Some(Source::Video)),
        ("mjpeg", true, true, None),
        ("iframe", false, true, None),
    ] {
        assert_eq!(source_of(true, format, feed, stream), expected);
        assert_eq!(source_of(false, format, feed, stream), None);
    }
    assert!(Live::start(Source::Still, false, 1).is_none());
    assert!(Live::start(Source::Video, true, 4).is_none());
    assert!(Live::start(Source::Video, false, 10).is_none());
    let mut l = live();
    for n in [1, 2, 4, 6] {
        assert!(l.set_rate(n))
    }
    assert!(!l.set_rate(30));
}
#[test]
fn still_watch_and_snapshot_are_cancellable() {
    let mut w = Watch::new(Source::Still, 1000.);
    for n in 0..=12 {
        assert_eq!(w.poll(n * 5000, 0), Step::Sample { tiles: true });
        w.complete(n * 5000);
    }
    assert_eq!(w.poll(60_001, 0), Step::Done);
    let mut one = Watch::new(Source::Video, 0.49);
    assert_eq!(one.poll(0, 0), Step::Sample { tiles: true });
    one.stop();
    one.complete(50);
    assert_eq!(one.poll(100, 100), Step::Done);
}
#[test]
fn one_job_no_fifo_and_no_result_after_stop_or_restart() {
    let mut l = live();
    let t = l.tick(frame(0)).unwrap();
    for i in 1..20 {
        assert!(l.tick(frame(i * 40)).is_none())
    }
    l.stop();
    assert!(!l.complete(t, frame(800), Some(vec![car(0.)])));
    assert!(l.tick(frame(900)).is_none());
    let mut next = live();
    let current = next.tick(frame(0)).unwrap();
    assert!(!next.complete(t, frame(10), Some(vec![])));
    assert!(next.complete(current, frame(10), Some(vec![])));
    assert!(!next.complete(current, frame(10), Some(vec![])));
}
#[test]
fn paused_hidden_seek_and_stream_change_invalidate_pending_boxes() {
    for changed in [
        Frame {
            playing: false,
            ..frame(320)
        },
        Frame {
            visible: false,
            ..frame(320)
        },
        Frame {
            media_ms: 5,
            ..frame(320)
        },
        Frame {
            stream: 9,
            ..frame(320)
        },
        frame(4500),
    ] {
        let mut l = live();
        let first = l.tick(frame(0)).unwrap();
        assert!(l.complete(first, frame(30), Some(vec![car(0.)])));
        let second = l.tick(frame(300)).unwrap();
        assert!(l.tick(changed).is_none());
        assert!(!l.complete(second, frame(350), Some(vec![car(3.)])));
        assert!(l.overlay().is_none());
        assert!(l.tick(frame(5000)).is_some());
    }
}
#[test]
fn stalled_source_and_hidden_window_have_different_deadlines() {
    let mut l = live();
    let t = l.tick(frame(0)).unwrap();
    assert!(l.complete(t, frame(0), Some(vec![])));
    for (now, status) in [
        (1201, Status::Waiting),
        (18_000, Status::Waiting),
        (18_001, Status::Stalled),
    ] {
        assert!(
            l.tick(Frame {
                media_ms: 0,
                ..frame(now)
            })
            .is_none()
        );
        assert_eq!(l.status(), &status);
    }
    assert!(l.tick(frame(20_000)).is_none());
    let mut hidden = live();
    for i in 0..50 {
        assert!(
            hidden
                .tick(Frame {
                    visible: false,
                    ..frame(i * 1000)
                })
                .is_none()
        )
    }
    assert!(hidden.tick(frame(50_000)).is_some());
}
#[test]
fn expired_or_failed_jobs_release_the_slot() {
    let mut l = live();
    let t = l.tick(frame(0)).unwrap();
    assert!(!l.complete(t, frame(901), Some(vec![car(2.)])));
    let t = l.tick(frame(950)).unwrap();
    assert!(!l.complete(t, frame(1000), None));
    let t = l.tick(frame(1200)).unwrap();
    assert!(l.complete(t, frame(1220), Some(vec![car(4.)])));
    l.tick(frame(2110));
    assert!(l.overlay().is_none());
}
#[test]
fn moving_objects_retire_but_parked_objects_are_not_counted_twice() {
    let mut t = Tracker::default();
    t.update(&[car(0.), car(100.)], 0.);
    t.update(&[car(10.), car(100.)], 250.);
    t.update(&[], 3000.);
    assert_eq!(t.update(&[car(100.)], 5000.).numbers, [Some(1)]);
    let counts = t.tally();
    assert_eq!((counts.vehicles, counts.moving, counts.standing), (2, 1, 1));
    t.discontinuity();
    assert_eq!(t.tally(), counts);
    assert_eq!(t.update(&[car(100.)], 0.).numbers, [None]);
}

#[test]
fn synthetic_video_keeps_advancing_under_slow_inference() {
    // A 25 fps CPU-only player. Read pixels before drawing the cyan overlay.
    // A synthetic job lasts 400 ms, ten display frames per completed job.
    let mut l = live();
    let mut pending = None;
    let mut updates = 0;
    let mut changed = 0;
    let mut drawn = 0;
    let mut prev = None;
    for i in 0..300usize {
        let f = frame(i as u64 * 40);
        let mut pixels = [[0u8; 3]; 96 * 48];
        let x = i % 84;
        for y in 20..26 {
            pixels[y * 96 + x..y * 96 + x + 12].fill([220; 3]);
        }
        if let Some((due, ticket, measurement)) = pending.take() {
            if i == due {
                assert!(l.complete(ticket, f, Some(vec![measurement])));
                updates += 1;
            } else {
                pending = Some((due, ticket, measurement))
            }
        }
        if let Some(ticket) = l.tick(f) {
            assert!(pending.is_none());
            let left = pixels.iter().position(|p| *p == [220; 3]).unwrap() % 96;
            pending = Some((i + 10, ticket, car(left as f64)));
        }
        if let Some(overlay) = l.overlay() {
            let left = overlay.detections[0].rect[0] as usize;
            let cyan = [0, 220, 255];
            for y in [19, 26] {
                pixels[y * 96 + left..y * 96 + left + 12].fill(cyan)
            }
            for y in 20..26 {
                pixels[y * 96 + left] = cyan;
                pixels[y * 96 + left + 11] = cyan;
            }
            assert!(pixels.contains(&cyan));
            drawn += 1;
        }
        let centre = pixels[22 * 96 + x + 5];
        assert!(centre == [220; 3] || centre == [0, 220, 255]);
        if prev.as_ref().is_some_and(|p| p != &pixels) {
            changed += 1
        }
        prev = Some(pixels);
    }
    assert_eq!((changed, updates, drawn), (299, 29, 290));
    l.stop();
    assert!(l.overlay().is_none());
    assert!(!l.complete(pending.unwrap().1, frame(12_000), Some(vec![])));
}

#[test]
fn unresponsive_detector_times_out_without_scheduling_more_work() {
    let mut l = live();
    let job = l.tick(frame(0)).unwrap();
    for i in 1..=500 {
        assert!(l.tick(frame(i * 40)).is_none());
    }
    assert_eq!(l.status(), &Status::DetectorTimeout);
    assert!(!l.complete(job, frame(20_000), Some(vec![])));
}
