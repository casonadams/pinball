// A standalone test executable built for both hosts by mise run test-traces.
mod flight;
mod replay;
mod routes;
use std::fmt::Write;

use pinball_core::{
    Mission, MissionStatus,
    Side::{Left, Right},
    Table,
};
use replay::{CADENCES, play, reentry};

// Require consecutive stationary samples at a hinge. A slow turn at the
// top of a bounce must not count as a new opportunity to aim.
#[derive(Default)]
struct Catch(u8);

impl Catch {
    fn settled(&mut self, table: &Table, (px, py): (f32, f32)) -> bool {
        let (x, y) = table.position();
        if (497.0..515.).contains(&y) && (x - px).abs() + (y - py).abs() < 0.0005 {
            self.0 += 1;
        } else {
            self.0 = 0;
        }
        if self.0 < 14 {
            return false;
        }
        assert!(table.flippers().iter().any(|bat| x == bat.pivot.0));
        true
    }
}

fn main() {
    let mut trace = String::new();
    for (charge, flip) in [
        (0.0, Some((238, Right))),
        (0.423 / 0.85, Some((552, Left))),
        (0.0, Some((233, Right))),
        (0.831 / 0.85, None),
        (0.507 / 0.85, Some((0, Right))),
        (0.071, Some((0, Right))),
        (0.760 / 0.85, Some((383, Left))),
        (1.0, None),
    ] {
        let baseline = play(CADENCES[0], charge, flip);
        for cadence in &CADENCES[1..] {
            assert_eq!(play(cadence, charge, flip), baseline);
        }
        for sample in baseline {
            writeln!(trace, "{sample:?}").unwrap();
        }
    }
    let flight = reentry(CADENCES[0]);
    assert!(matches!(
        flight.last().unwrap().status.mission,
        MissionStatus::Complete {
            mission: Mission::ReentryTraining,
            ..
        }
    ));
    for cadence in &CADENCES[1..] {
        assert_eq!(reentry(cadence), flight);
    }
    for sample in flight {
        writeln!(trace, "{sample:?}").unwrap();
    }
    flight::play(&mut trace);
    #[cfg(not(target_arch = "wasm32"))]
    print!("{trace}");
    #[cfg(target_arch = "wasm32")]
    assert!(std::hint::black_box(trace.as_bytes()) == include_bytes!(env!("PINBALL_TRACE")));
}
