// A standalone test executable built for both hosts by mise run test-traces.
mod replay;
use std::fmt::Write;

use pinball_core::Side::{Left, Right};
use replay::{CADENCES, play};

fn main() {
    let mut trace = String::new();
    for (charge, held) in [
        (0.0, None),
        (0.146, Some(Right)),
        (0.286, None),
        (0.494, Some(Right)),
        (0.6, Some(Right)),
        (0.92, Some(Left)),
        (1.0, None),
    ] {
        let baseline = play(CADENCES[0], charge, held);
        for cadence in &CADENCES[1..] {
            assert_eq!(play(cadence, charge, held), baseline);
        }
        for sample in baseline {
            writeln!(trace, "{sample:?}").unwrap();
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    print!("{trace}");
    #[cfg(target_arch = "wasm32")]
    assert!(std::hint::black_box(trace.as_bytes()) == include_bytes!(env!("PINBALL_TRACE")));
}
