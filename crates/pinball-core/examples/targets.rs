//! List the shots available from a clean catch. No player assists, nudges,
//! hidden state edits or extra strokes after the ball comes back into reach.
//! Run with cargo run --release -p pinball-core --example targets
//! Add -- --check to list any contacts lost after a layout change.
use pinball_core::{
    FLIPPER_RADIUS, FLIPPER_Y, Shot, Side,
    Side::{Left, Right},
    TICKS_PER_SECOND, Table, TableEvent,
};

#[path = "targets/report.rs"]
mod report;
use report::{Contact, Report};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Play {
    Hold,
    Release,
    LeftOnly,
    RightOnly,
    Both,
}

impl Play {
    fn select(self, table: &mut Table) {
        table.set_flipper(Left, matches!(self, Self::LeftOnly | Self::Both));
        table.set_flipper(Right, matches!(self, Self::RightOnly | Self::Both));
    }
}

fn release(t: &mut Table) {
    t.set_flipper(Left, false);
    t.set_flipper(Right, false);
}

fn wait(table: &mut Table, ticks: u32) {
    for _ in 0..ticks {
        table.tick();
    }
}

fn caught(side: Side, well: bool) -> Table {
    let mut t = Table::default();
    let start = if well { Left } else { side };
    t.launch(if start == Left { 0.200 / 0.85 } else { 0. });
    t.set_flipper(start, true);
    wait(&mut t, 5 * TICKS_PER_SECOND);
    if well {
        // Five ordinary Hyperspace returns. Divert only the last one
        // when we want to sample the lit well from a right catch.
        for i in 0..5 {
            release(&mut t);
            wait(&mut t, 72);
            t.set_flipper(Left, true);
            wait(&mut t, 54);
            if side == Right && i == 4 {
                t.set_flipper(Right, true);
            }
            wait(&mut t, 480);
        }
    }
    let (x, y) = t.flippers()[side as usize].pivot;
    let p = t.position();
    wait(&mut t, 12);
    assert!(t.is_live() && p == t.position());
    assert!((p.0 - x).abs() < FLIPPER_RADIUS && (p.1 - y).abs() < 20.);
    assert_eq!(t.status().gravity_well, well);
    release(&mut t);
    t
}

#[derive(Default)]
struct Flight {
    clear: bool,
    deflected: bool,
    horizontal: f32,
}

impl Flight {
    fn back_at_bats(&mut self, t: &Table) -> bool {
        let (x, y) = t.position();
        self.clear |= y < FLIPPER_Y - 40.;
        // Continue down the two outside drains through the outlane switches.
        self.clear && y >= FLIPPER_Y - 40. && (24. ..=360.).contains(&x)
    }

    fn observe(&mut self, prior: (f32, f32), t: &Table) {
        let (x, y) = t.position();
        let dx = x - prior.0;
        if self.clear && t.active_shot().is_none() {
            self.deflected |= y > prior.1 || dx * self.horizontal < 0.;
        }
        self.deflected |= t.rolling_back();
        self.horizontal = dx;
    }
}

#[derive(Clone, Copy)]
struct Attempt {
    side: Side,
    roll: u32,
    play: Play,
}

impl Attempt {
    fn fire(self, mut t: Table, report: &mut Report) {
        let mut flight = Flight::default();
        let well = t.status().gravity_well;
        t.set_flipper(self.side, true);
        for tick in 0..6 * TICKS_PER_SECOND {
            if self.play != Play::Hold {
                if tick == 12 {
                    release(&mut t);
                }
                if tick == 54 {
                    if t.active_shot().is_none() {
                        break;
                    }
                    self.play.select(&mut t);
                }
            }
            let prior = t.position();
            let hit = t.tick();
            if !t.is_live() || t.recovering() || flight.back_at_bats(&t) {
                break;
            }
            if !flight.clear && tick > 48 {
                break;
            }
            if let Some(event) = hit {
                if !well || event == TableEvent::Shot(Shot::GravityWell) {
                    let contact = Contact::new(event, t.position());
                    report.record(self, (contact, flight.deflected));
                }
                flight.deflected |= !matches!(
                    event,
                    TableEvent::Spinner(_)
                        | TableEvent::Lane(_)
                        | TableEvent::SpaceWarp
                        | TableEvent::Reentry(_)
                        | TableEvent::Refuel(_)
                );
            }
            flight.observe(prior, &t);
        }
    }
}

fn main() -> Result<(), String> {
    let mut report = Report::new();
    for side in [Left, Right] {
        for well in [false, true] {
            let mut t = caught(side, well);
            for roll in 0..TICKS_PER_SECOND {
                for play in [
                    Play::Hold,
                    Play::Release,
                    Play::LeftOnly,
                    Play::RightOnly,
                    Play::Both,
                ] {
                    Attempt { side, roll, play }.fire(t, &mut report);
                }
                t.tick();
            }
        }
    }
    if std::env::args().nth(1).as_deref() == Some("--check") {
        report.check()
    } else {
        report.print();
        Ok(())
    }
}
