use std::time::Duration;

use pinball_core::{FrameClock, Nudge, Shot, Side, Status, Table};

pub const CADENCES: &[&[u64]] = &[&[5], &[16, 17], &[4, 28, 9, 49, 50]];

#[derive(Debug, PartialEq)]
pub struct Sample {
    pub status: Status,
    shot: Option<Shot>,
    position: [u32; 2],
    flippers: [u32; 2],
}

fn sample(table: &Table) -> Sample {
    let (x, y) = table.position();
    Sample {
        status: table.status(),
        shot: table.active_shot(),
        position: [x.to_bits(), y.to_bits()],
        flippers: table.flippers().map(|bat| bat.tip.1.to_bits()),
    }
}

pub fn play(cadence_ms: &[u64], charge: f32, flip: Option<(usize, Side)>) -> Vec<Sample> {
    let mut clock = FrameClock::default();
    let mut table = Table::default();
    table.launch(charge);
    let mut remaining = 6_000;
    let mut trace = Vec::with_capacity(720);
    for &frame in cadence_ms.iter().cycle() {
        let elapsed = remaining.min(frame);
        remaining -= elapsed;
        for _ in 0..clock.advance(Duration::from_millis(elapsed)) {
            if let Some((tick, side)) = flip
                && trace.len() == tick
            {
                table.set_flipper(side, true);
            }
            match trace.len() {
                400 => table.set_flipper(Side::Right, false),
                482 => table.set_flipper(Side::Left, true),
                535 => table.set_flipper(Side::Left, false),
                570 => table.nudge(Nudge::Right),
                _ => {}
            }
            table.tick();
            trace.push(sample(&table));
        }
        if remaining == 0 {
            break;
        }
    }
    assert_eq!(trace.len(), 720);
    trace
}
