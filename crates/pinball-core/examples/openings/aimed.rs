//! Vary every press independently, starting each shot at a settled catch.
//! A drain, missed catch or unfinished mission ends that sequence.
use pinball_core::{
    FLIPPER_RADIUS, Mission, MissionStatus,
    Side::{Left, Right},
    TICKS_PER_SECOND, Table,
};

const RAMP: u32 = 56;
const ORBIT: u32 = 72;

pub(super) fn catch(mut table: Table, side: pinball_core::Side) -> Option<Table> {
    let (x, y) = table.flippers()[side as usize].pivot;
    let mut settled = 0;
    for _ in 0..6 * TICKS_PER_SECOND {
        let last = table.position();
        table.tick();
        if !table.is_live() {
            break;
        }
        let (bx, by) = table.position();
        if (x - bx).abs() < FLIPPER_RADIUS && (y - by).abs() < 20. && last == (bx, by) {
            settled += 1;
            if settled == 12 {
                return Some(table);
            }
        } else {
            settled = 0;
        }
    }
    None
}

fn shoot(mut table: Table, roll: u32) -> Option<Table> {
    let side = if table.position().0 < pinball_core::CENTER_X {
        Left
    } else {
        Right
    };
    table.set_flipper(side, false);
    for _ in 0..roll {
        table.tick();
    }
    table.set_flipper(side, true);
    if side == Left {
        for _ in 0..54 {
            table.tick();
        }
        table.set_flipper(Left, false);
        table.set_flipper(Right, true);
    }
    catch(table, Right)
}

fn completions(table: Table, shots: &[u32], goal: (Mission, u32)) -> u32 {
    let (mission, offset) = goal;
    let Some((&mark, rest)) = shots.split_first() else {
        let award = MissionStatus::Complete {
            mission,
            points: 500_000,
        };
        return u32::from(table.status().mission == award);
    };
    // Reuse the same catch for every possible timing of the next shot.
    (mark - offset..=mark + offset)
        .filter_map(|roll| shoot(table, roll))
        .map(|caught| completions(caught, rest, goal))
        .sum()
}

pub(super) fn report() {
    for (mission, aim, shots) in [
        (
            Mission::TargetPractice,
            Some(Left),
            &[RAMP, ORBIT, ORBIT][..],
        ),
        (Mission::ReentryTraining, None, &[RAMP, ORBIT, ORBIT, ORBIT]),
        (Mission::LaunchTraining, Some(Right), &[RAMP; 4]),
    ] {
        let mut table = Table::default();
        if let Some(side) = aim {
            table.set_flipper(side, true);
        }
        table.launch(1.);
        let side = aim.unwrap_or(Right);
        table.set_flipper(side, true);
        let first = catch(table, side).expect("catch after a full plunge");
        assert_eq!(first.status().mission, MissionStatus::Ready(mission));
        for offset in [2, 3, 4, 6] {
            let made = completions(first, shots, (mission, offset));
            let plays = (2 * offset + 1).pow(shots.len() as u32);
            println!("{} ±{offset} ticks    {made}/{plays}", mission.name());
        }
    }
}
