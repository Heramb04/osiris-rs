//! Decision logic for the eight-camera wall. IDs and streams stay in the application.
pub const MAX: usize = 8;

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    /// Bit i refers to position i in the previous wall.
    pub retain: u8,
    pub admit: usize,
}

/// The caller deduplicates requested IDs and supplies the positions of requested
/// cameras that are already open. A normal click must never evict a camera.
pub fn plan(len: usize, requested: u8, fresh: usize, make_room: bool) -> Option<Plan> {
    if len > MAX {
        return None;
    }
    let mut retain = ((1u16 << len) - 1) as u8;
    let mut room = MAX - len;
    if make_room {
        for i in 0..len {
            if room >= fresh {
                break;
            }
            let bit = 1 << i;
            if requested & bit == 0 {
                retain &= !bit;
                room += 1
            }
        }
    }
    Some(Plan {
        retain,
        admit: room.min(fresh),
    })
}
pub fn columns(n: usize) -> usize {
    match n {
        0 | 1 => 1,
        2..=4 => 2,
        5 | 6 => 3,
        _ => 4,
    }
}
pub fn spotlight(n: usize) -> (usize, usize) {
    let others = n.saturating_sub(1).max(1);
    let side = if others > 4 { 2 } else { 1 };
    (side, others.div_ceil(side))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passage {
    pub vehicles: u64,
    pub people: u64,
    pub moving: u64,
    pub standing: u64,
}
#[derive(Debug, Default)]
pub struct Totals {
    pub analysed: usize,
    pub working: usize,
    pub vehicles: u64,
    pub people: u64,
    pub streams: usize,
    pub passing: Passage,
    pub busiest: Option<(usize, u64)>,
}
#[derive(Debug, Default)]
pub struct Reading {
    pub vehicles: u64,
    pub people: u64,
    pub passing: Option<Passage>,
}
impl Totals {
    /// A working camera can lack a first result. Frame counts and cumulative
    /// watch tallies describe different things and must remain independent.
    pub fn add(&mut self, index: usize, working: bool, reading: Option<Reading>) {
        self.working += usize::from(working);
        let Some(r) = reading else { return };
        self.analysed += 1;
        self.vehicles += r.vehicles;
        self.people += r.people;
        if r.vehicles > self.busiest.map_or(0, |(_, n)| n) {
            self.busiest = Some((index, r.vehicles));
        }
        if let Some(p) = r.passing {
            self.streams += 1;
            self.passing.vehicles += p.vehicles;
            self.passing.people += p.people;
            self.passing.moving += p.moving;
            self.passing.standing += p.standing;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_capacity_and_request_mask_keeps_protected_cameras() {
        for n in 0..=8 {
            for wanted in 0..1u16 << n {
                for fresh in 0..=12 {
                    for evict in [false, true] {
                        let p = plan(n, wanted as u8, fresh, evict).unwrap();
                        let retained = p.retain.count_ones() as usize;
                        assert!(retained + p.admit <= 8);
                        assert_eq!(p.retain & wanted as u8, wanted as u8);
                        let available = if evict {
                            8 - wanted.count_ones() as usize
                        } else {
                            8 - n
                        };
                        assert_eq!(p.admit, available.min(fresh));
                        assert_eq!(retained, n.min(8 - p.admit));
                    }
                }
            }
        }
        assert!(plan(9, 0, 0, true).is_none());
    }
    #[test]
    fn eviction_preserves_requested_tiles_and_removes_oldest_first() {
        assert_eq!(
            plan(8, 2, 2, true),
            Some(Plan {
                retain: 0b11111010,
                admit: 2
            })
        );
        assert_eq!(
            plan(8, 0, 1, false),
            Some(Plan {
                retain: 255,
                admit: 0
            })
        );
    }
    #[test]
    fn missing_results_ties_and_zero_traffic() {
        let mut t = Totals::default();
        t.add(0, true, None);
        t.add(1, false, Some(Reading::default()));
        assert!(t.busiest.is_none());
        for i in 2..4 {
            t.add(
                i,
                true,
                Some(Reading {
                    vehicles: 4,
                    people: 2,
                    passing: Some(Passage {
                        vehicles: 30,
                        moving: 25,
                        standing: 5,
                        people: 1,
                    }),
                }),
            );
        }
        assert_eq!(t.busiest, Some((2, 4)));
        assert_eq!((t.working, t.analysed, t.vehicles, t.people), (3, 3, 8, 4));
        assert_eq!(
            (t.streams, t.passing.vehicles, t.passing.people),
            (2, 60, 2)
        );
    }
}
