use std::time::Duration;

use pinball_core::{FrameClock, Nudge, Shot, Side, Status, TICKS_PER_SECOND, Table, TableEvent};

pub const CADENCES: &[&[u64]] = &[&[5], &[16, 17], &[4, 28, 9, 49, 50]];

#[derive(Debug, PartialEq)]
pub struct Sample {
    pub status: Status,
    contact: Option<TableEvent>,
    shot: Option<Shot>,
    position: [u32; 2],
    height: u32,
    rolling_back: bool,
    flippers: [u32; 2],
}

fn sample(table: &Table, contact: Option<TableEvent>) -> Sample {
    let (x, y) = table.position();
    Sample {
        status: table.status(),
        contact,
        shot: table.active_shot(),
        position: [x.to_bits(), y.to_bits()],
        height: table.elevation().to_bits(),
        rolling_back: table.rolling_back(),
        flippers: table.flippers().map(|bat| bat.tip.1.to_bits()),
    }
}

pub fn play(cadence_ms: &[u64], charge: f32, flip: Option<(usize, Side)>) -> Vec<Sample> {
    simulate(cadence_ms, 6, |table, tick| {
        if tick == 0 {
            table.launch(charge);
        }
        if let Some((at, side)) = flip
            && tick == at
        {
            table.set_flipper(side, true);
        }
        match tick {
            400 => table.set_flipper(Side::Right, false),
            464 => table.set_flipper(Side::Right, true),
            520 => table.set_flipper(Side::Left, true),
            543 => table.set_flipper(Side::Left, false),
            578 => table.nudge(Nudge::Right),
            _ => {}
        }
    })
}

pub fn reentry(cadence_ms: &[u64]) -> Vec<Sample> {
    // Full plunge, right catch, blue mark to accept, then three green tips.
    simulate(cadence_ms, 24, |table, tick| {
        if tick == 0 {
            table.launch(1.0);
        }
        match tick {
            0 | 544 | 1001 | 1641 | 2281 => table.set_flipper(Side::Right, true),
            480 | 920 | 1560 | 2200 => table.set_flipper(Side::Right, false),
            _ => {}
        }
    })
}

fn simulate(cadence_ms: &[u64], seconds: u32, input: impl Fn(&mut Table, usize)) -> Vec<Sample> {
    let mut clock = FrameClock::default();
    let mut table = Table::default();
    let mut remaining = u64::from(seconds) * 1000;
    let ticks = (seconds * TICKS_PER_SECOND) as usize;
    let mut trace = Vec::with_capacity(ticks);
    for &frame in cadence_ms.iter().cycle() {
        let elapsed = remaining.min(frame);
        remaining -= elapsed;
        for _ in 0..clock.advance(Duration::from_millis(elapsed)) {
            input(&mut table, trace.len());
            let contact = table.tick();
            trace.push(sample(&table, contact));
        }
        if remaining == 0 {
            break;
        }
    }
    assert_eq!(trace.len(), ticks);
    trace
}
