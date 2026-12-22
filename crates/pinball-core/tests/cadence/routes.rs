//! Branch from ranks earned in the one-ball run. Play the other missions
//! from an actual drain and relaunch, without injecting contacts or awards.
use std::fmt::Write;

use pinball_core::{
    Mission::{self, *},
    MissionStatus, Nudge, Rank,
    Side::{Left, Right},
    Table,
};

use Stroke::*;

#[derive(Clone, Copy, Debug)]
enum Stroke {
    Flip(u32),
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
            Orange | Hazards => 44,
            Transfer => 66,
        }
    }

    fn play(self, t: &mut Table) {
        let (arm, other) = if t.position().0 < 150. {
            (Left, Right)
        } else {
            (Right, Left)
        };
        t.set_flipper(Left, false);
        t.set_flipper(Right, false);
        let roll = self.roll();
        // Raise the other arm early to operate a gate, late to catch
        // a cross-table return without changing the gate.
        let gate = matches!(self, Transfer | Hazards | Orange);
        let other_press = roll + if gate { 54 } else { 168 };
        let mut catch = super::Catch::default();
        for tick in 0..1_440 {
            if tick == roll {
                t.set_flipper(arm, true);
            }
            if matches!(self, Orange) && tick == roll + 46 {
                t.set_flipper(arm, false);
            }
            if tick == other_press {
                t.set_flipper(other, true);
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
    let special = matches!(mission, Science | Secret | CosmicPlague | TimeWarp);
    t.set_flipper(
        Left,
        matches!(mission, AlienMenace | BlackHoleThreat | DoomsdayMachine),
    );
    t.launch(if special { 0. } else { 1. });
    t.set_flipper(Left, false);
    t.set_flipper(Right, true);
    for _ in 0..480 {
        t.tick();
    }
    if special {
        Orange.play(&mut t);
        Transfer.play(&mut t);
    }
    assert_eq!(t.status().mission, MissionStatus::Ready(mission));
    Flip(44).play(&mut t);
    assert!(
        matches!(t.status().mission, MissionStatus::Active { mission: current, .. } if current == mission)
    );
    t
}

pub fn check(table: Table, trace: &mut String) {
    let mut win = |mission, strokes: &[Stroke]| {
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
    };
    let orbit = Flip(66);
    let outlane = Push(68, Nudge::Up, 302);
    match table.status().rank {
        Rank::Cadet => win(Science, &[Transfer, orbit, Orange, Transfer, Orange]),
        Rank::Ensign => {
            win(
                AlienMenace,
                &[
                    Push(68, Nudge::Left, 250),
                    Transfer,
                    Push(66, Nudge::Up, 248),
                    Transfer,
                    orbit,
                    orbit,
                ],
            );
            win(Rescue, &[outlane, Transfer]);
            win(Secret, &[Flip(60), Transfer, Flip(20), Flip(72)]);
        }
        Rank::Captain => {
            win(
                BlackHoleThreat,
                &[
                    Push(66, Nudge::Left, 274),
                    Hazards,
                    Transfer,
                    Orange,
                    Transfer,
                    Flip(52),
                ],
            );
            win(
                SpaceRadiation,
                &[Transfer, Transfer, Push(66, Nudge::Left, 170)],
            );
            let mut spins = vec![Transfer; 10];
            spins.push(Push(52, Nudge::Right, 78));
            win(CosmicPlague, &spins);
        }
        Rank::Commander => {
            // Relight the right kickback between each pair of crossings.
            let mut crossings = [outlane, Transfer, Hazards, Transfer].repeat(2);
            crossings.push(outlane);
            win(DoomsdayMachine, &crossings);
            win(Recon, &[orbit; 7]);
            let mut rebounds = vec![Flip(36); 6];
            rebounds.extend([Flip(16), Flip(44)]);
            win(TimeWarp, &rebounds);
        }
        _ => {}
    }
}
