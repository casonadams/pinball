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
        if (395.0..425.).contains(&y) && (x - px).abs() + (y - py).abs() < 0.0005 {
            self.0 += 1;
        } else {
            self.0 = 0;
        }
        if self.0 < 14 {
            return false;
        }
        assert!((x - 216.).abs() < 1. || (x - 81.).abs() < 1.);
        true
    }
}

fn main() {
    let mut trace = String::new();
    for (charge, flip) in [
        (0.0, Some((216, Right))),
        (0.020 / 0.85, Some((222, Right))),
        (0.307 / 0.85, Some((251, Right))),
        (0.831 / 0.85, None),
        (0.700 / 0.85, Some((314, Right))),
        (0.071, Some((0, Right))),
        (0.754 / 0.85, Some((136, Left))),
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
