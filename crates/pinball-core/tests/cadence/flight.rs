//! A complete promotion run with only player inputs. This longer replay
//! runs in the optimized native and Wasm trace executables.
use std::fmt::Write;

use pinball_core::{
    BallStatus, Mission, MissionStatus, Rank, Shot,
    Side::{Left, Right},
    Table,
};

use Stroke::*;

#[derive(Clone, Copy, Debug)]
enum Stroke {
    Ramp,
    Orbit,
    Multiplier,
    Refuel,
    Hazards,
    Select,
    Pocket,
    Well,
}

impl Stroke {
    fn roll(self) -> u32 {
        match self {
            Ramp | Hazards | Select | Well => 56,
            Orbit | Multiplier | Refuel => 72,
            Pocket => 30,
        }
    }

    fn shot(self) -> Shot {
        match self {
            Ramp | Hazards | Select => Shot::LaunchRamp,
            Orbit | Multiplier => Shot::Orbit,
            Refuel => Shot::Hyperspace,
            Pocket => Shot::RedWormhole,
            Well => Shot::GravityWell,
        }
    }
}

struct Flight<'a> {
    table: Table,
    trace: &'a mut String,
    tick: u32,
    stages: u8,
    won: Vec<Mission>,
}

impl Flight<'_> {
    fn advance(&mut self) {
        self.table.tick();
        self.tick += 1;
        let status = self.table.status();
        if let MissionStatus::Complete { mission, .. } = status.mission
            && !self.won.contains(&mission)
        {
            self.won.push(mission);
        }
        if let MissionStatus::Active {
            mission: Mission::Maelstrom,
            ..
        } = status.mission
        {
            self.stages |= 1 << status.mission_stage;
        }
    }

    fn catch(&mut self) {
        let mut catch = super::Catch::default();
        for _ in 0..840 {
            let before = self.table.position();
            self.advance();
            if catch.settled(&self.table, before) {
                return;
            }
        }
        panic!("No return at tick {}: {:?}", self.tick, self.table.status());
    }

    fn shoot(&mut self, stroke: Stroke) {
        let side = if self.table.position().0 < pinball_core::CENTER_X {
            Left
        } else {
            Right
        };
        self.table.set_flipper(Left, false);
        self.table.set_flipper(Right, false);
        for _ in 0..stroke.roll() {
            self.advance();
        }
        self.table.set_flipper(side, true);
        for _ in 0..140 {
            self.advance();
            if self.table.active_shot().is_some() {
                break;
            }
        }
        assert_eq!(self.table.active_shot(), Some(stroke.shot()), "{stroke:?}");
        for _ in 0..18 {
            self.advance();
        }
        match stroke {
            Hazards | Multiplier => self.table.set_flipper(Left, true),
            Refuel => self.table.set_flipper(Right, true),
            Select => {
                self.table.set_flipper(Right, false);
                self.table.set_flipper(Left, true);
            }
            Ramp => {
                self.table.set_flipper(Left, false);
                self.table.set_flipper(Right, true);
            }
            Orbit | Pocket | Well => {}
        }
        self.catch();
        let status = self.table.status();
        assert_eq!(status.ball, BallStatus::Live(3));
        writeln!(
            self.trace,
            "{} {stroke:?} {:?} {status:?}",
            self.tick,
            self.table.position()
        )
        .unwrap();
    }

    fn play(&mut self, strokes: &[Stroke]) {
        for &stroke in strokes {
            // Collect the fifth Hyper award before attempting another
            // centre shot. The lit well sits in front of the ramp.
            if self.table.status().gravity_well && stroke.shot() == Shot::LaunchRamp {
                self.shoot(Well);
            }
            self.shoot(stroke);
        }
    }

    fn promote(&mut self, rank: Rank, mission: &[Stroke]) {
        // These missions earn enough cells in at most three completions.
        for _ in 0..3 {
            self.play(&[Multiplier, Refuel, Ramp]);
            self.play(mission);
            if self.table.status().rank == rank {
                break;
            }
        }
        assert_eq!(self.table.status().rank, rank);
        super::routes::check(self.table, self.trace);
    }
}

pub fn play(trace: &mut String) {
    let mut flight = Flight {
        table: Table::default(),
        trace,
        tick: 0,
        stages: 0,
        won: Vec::new(),
    };
    flight.table.set_flipper(Left, true);
    flight.table.launch(1.);
    flight.catch();
    flight.play(&[Ramp, Orbit, Orbit]);
    super::routes::check(flight.table, flight.trace);
    flight.promote(Rank::Ensign, &[Ramp; 3]);
    let targets = [Multiplier, Refuel, Multiplier, Refuel, Multiplier, Refuel];
    flight.promote(Rank::Lieutenant, &targets);
    flight.promote(Rank::Captain, &targets);
    flight.promote(Rank::LieutenantCommander, &[Hazards, Refuel]);
    flight.promote(Rank::Commander, &[Hazards, Refuel]);
    flight.promote(Rank::Commodore, &[Orbit; 3]);
    flight.promote(Rank::Admiral, &[Orbit; 3]);

    // Drop the three multiplier targets, then use the red bank for
    // standups and the return lanes. The Hyper spinner sets up pocket 2.
    flight.play(&[Select, Refuel, Ramp, Multiplier, Refuel]);
    flight.play(&[Hazards, Refuel, Hazards, Refuel]);
    flight.play(&[Hazards, Refuel, Pocket, Hazards, Refuel]);
    let status = flight.table.status();
    assert_eq!(flight.stages, 0xff);
    assert_eq!(
        status.mission,
        MissionStatus::Complete {
            mission: Mission::Maelstrom,
            points: 5_000_000
        }
    );
    assert_eq!(status.rank, Rank::FleetAdmiral);
    assert_eq!(
        flight.won,
        [
            Mission::TargetPractice,
            Mission::LaunchTraining,
            Mission::BugHunt,
            Mission::StrayComet,
            Mission::SatelliteRetrieval,
            Mission::Maelstrom,
        ]
    );
}
