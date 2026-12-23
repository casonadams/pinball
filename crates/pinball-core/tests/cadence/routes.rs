//! Branch from ranks earned in the one-ball run. Play the other missions
//! from an actual drain and relaunch, without injecting contacts or awards.
use std::fmt::Write;

use pinball_core::{
    Mission::{self, *},
    MissionStatus, Nudge, Rank,
    Side::{self, Left, Right},
    Table,
};

use Stroke::*;

#[derive(Clone, Copy, Debug)]
enum Stroke {
    Flip(u32),
    TapTip,
    Push(u32, Nudge, u32),
    Orange,
    Hazards,
    Transfer,
}

impl Stroke {
    // Times are ticks from releasing a settled catch. Transfer opens the
    // gate on Orbit from the right or Hyperspace from the left.
    fn roll(self) -> u32 {
        match self {
            Flip(n) | Push(n, ..) => n,
            Orange | Hazards => 64,
            Transfer | TapTip => 81,
        }
    }

    // Gate inputs are relative to the flip. On other shots raise
    // the second arm late enough to catch without steering a gate.
    fn buttons(self, t: &mut Table, (arm, elapsed): (Side, u32)) {
        let other = if arm == Left { Right } else { Left };
        match (self, elapsed) {
            (_, 0) => t.set_flipper(arm, true),
            (TapTip, 12) | (Orange, 46) => t.set_flipper(arm, false),
            (Transfer | Orange | Hazards, 54) => t.set_flipper(other, true),
            (TapTip, 168) => {
                t.set_flipper(arm, true);
                t.set_flipper(other, true);
            }
            (Flip(_) | Push(..), 168) => t.set_flipper(other, true),
            _ => {}
        }
    }

    fn play(self, t: &mut Table) {
        let arm = if t.position().0 < pinball_core::CENTER_X {
            Left
        } else {
            Right
        };
        t.set_flipper(Left, false);
        t.set_flipper(Right, false);
        let roll = self.roll();
        let mut catch = super::Catch::default();
        for tick in 0_u32..1_440 {
            if let Some(elapsed) = tick.checked_sub(roll) {
                self.buttons(t, (arm, elapsed));
            }
            if let Push(_, direction, at) = self
                && tick == at
            {
                t.nudge(direction);
            }
            let before = t.position();
            t.tick();
            assert!(t.is_live(), "Drain on {self:?}");
            if matches!(t.status().mission, MissionStatus::Complete { .. }) {
                return;
            }
            if tick > roll && catch.settled(t, before) {
                return;
            }
        }
        panic!("No catch or award on {self:?} at {:?}", t.position());
    }
}

fn accept(mut t: Table, mission: Mission) -> Table {
    // Let any raised center post expire before dropping the current ball.
    for _ in 0..1_250 {
        if !t.status().center_post {
            break;
        }
        t.tick();
    }
    t.set_flipper(Left, false);
    t.set_flipper(Right, false);
    for _ in 0..700 {
        if !t.is_live() {
            break;
        }
        t.tick();
    }
    assert!(!t.is_live());
    let special = matches!(
        mission,
        Science | Secret | CosmicPlague | TimeWarp | Maelstrom
    );
    let from_left = matches!(mission, AlienMenace | BlackHoleThreat | DoomsdayMachine);
    t.set_flipper(Left, from_left);
    t.launch(if special { 0. } else { 1. });
    t.set_flipper(Right, !from_left);
    for _ in 0..480 {
        t.tick();
    }
    if special {
        Orange.play(&mut t);
        Transfer.play(&mut t);
    }
    assert_eq!(t.status().mission, MissionStatus::Ready(mission));
    Flip(64).play(&mut t);
    assert!(
        matches!(t.status().mission, MissionStatus::Active { mission: current, .. } if current == mission)
    );
    t
}

fn finish((table, trace): (Table, &mut String), mission: Mission, strokes: &[Stroke]) {
    let mut t = accept(table, mission);
    for stroke in strokes {
        stroke.play(&mut t);
        writeln!(
            trace,
            "Branch {mission:?} {stroke:?} {:?} {:?}",
            t.position(),
            t.status()
        )
        .unwrap();
    }
    let MissionStatus::Complete {
        mission: won,
        points,
    } = t.status().mission
    else {
        panic!("Expected {mission:?}, got {:?}", t.status().mission);
    };
    assert_eq!(won, mission);
    assert!(points > 0);
}

// Maelstrom's refill and ramp are consecutive objectives. Clear the
// crest twice before spinning the right flag and taking pocket 2.
const MAELSTROM: &[Stroke] = &[
    Transfer,
    Transfer,
    Hazards,
    Transfer,
    Hazards,
    Flip(64),
    Flip(64),
    Flip(46),
    Flip(40),
    Hazards,
    Flip(81),
];

pub fn check(table: Table, trace: &mut String) {
    let mut win = |mission, strokes: &[Stroke]| finish((table, trace), mission, strokes);
    let tip = Flip(81);
    match table.status().rank {
        Rank::Cadet => win(Science, &[Transfer, Transfer, Orange, Transfer, tip]),
        Rank::Ensign => {
            win(AlienMenace, &[Push(82, Nudge::Up, 219)]);
            win(AlienMenace, &[tip, TapTip, tip, tip]);
            win(Rescue, &[tip, Transfer, Transfer]);
            // With only the top booster up, the far exit of Orbit hits
            // it and preserves the return for the next shot.
            win(Rescue, &[Flip(46), Flip(45), TapTip, Transfer, tip]);
            win(Secret, &[Transfer, Flip(40), Transfer, Flip(40), Flip(78)]);
        }
        Rank::Captain => {
            win(BlackHoleThreat, &[Hazards, Flip(70), Flip(71), Flip(71)]);
            win(
                BlackHoleThreat,
                &[Hazards, Flip(70), Transfer, Flip(54), Flip(52)],
            );
            win(
                BlackHoleThreat,
                &[Push(59, Nudge::Up, 209), Flip(52), Flip(70), Flip(52)],
            );
            win(SpaceRadiation, &[Flip(85), Flip(40)]);
            win(SpaceRadiation, &[Transfer, TapTip, Flip(40)]);
            let mut fast_flags = vec![Flip(46); 8];
            fast_flags.push(Flip(70));
            win(CosmicPlague, &fast_flags);
            let mut flags = [Transfer, Transfer].repeat(8);
            flags.push(Flip(70));
            win(CosmicPlague, &flags);
            let spin = Push(78, Nudge::Up, 156);
            win(CosmicPlague, &[spin, spin, spin, Flip(70)]);
        }
        Rank::Commander => {
            win(DoomsdayMachine, &[Flip(39), Flip(39), Flip(39)]);
            win(Recon, &[Hazards, Transfer].repeat(5));
            // Each short backhand scores a sling and comes back to the
            // same arm. Refuel before the second set of rebounds.
            let mut warp = vec![Flip(14); 16];
            warp.push(Flip(64));
            warp.extend([Flip(14); 9]);
            warp.push(Flip(64));
            win(TimeWarp, &warp);
            let sling = Push(88, Nudge::Right, 116);
            win(TimeWarp, &[sling, sling, sling, Flip(64)]);
        }
        Rank::Admiral => win(Maelstrom, MAELSTROM),
        _ => {}
    }
}
