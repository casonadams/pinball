//! Run the same flipper controller through the first drain or 60 seconds,
//! even if a mission finishes. Normalize contacts by actual time in play.
use super::Player;
use pinball_core::{Shot, TICKS_PER_SECOND, Table, TableEvent};

#[derive(Default)]
struct Totals {
    ticks: u32,
    riding: u32,
    ramp: u32,
    orbit: u32,
    hyper: u32,
    repeats: u32,
    targets: u32,
    bumpers: u32,
}

impl Totals {
    fn play(&mut self, ms: u32, height: u32) {
        let mut player = Player::new(ms, height);
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        let mut previous = None;
        for tick in 0..60 * TICKS_PER_SECOND {
            if tick % 2 == 0 {
                player.react(&mut table, tick);
            }
            let event = table.tick();
            self.ticks += 1;
            if !table.is_live() {
                break;
            }
            self.riding += u32::from(table.active_shot().is_some());
            // A rollover, sling or spinner on the return isn't a new aim.
            // A different shot, bumper or target breaks the streak.
            match event {
                Some(TableEvent::Shot(shot)) => {
                    match shot {
                        Shot::LaunchRamp => self.ramp += 1,
                        Shot::Orbit => self.orbit += 1,
                        Shot::Hyperspace => self.hyper += 1,
                        _ => {
                            previous = None;
                            continue;
                        }
                    }
                    self.repeats += u32::from(previous.replace(shot) == Some(shot));
                }
                Some(TableEvent::Target(_)) => {
                    self.targets += 1;
                    previous = None;
                }
                Some(
                    TableEvent::AttackBumper
                    | TableEvent::SatelliteBumper
                    | TableEvent::LaunchBumper,
                ) => {
                    self.bumpers += 1;
                    previous = None;
                }
                _ => {}
            }
        }
    }
}

pub(super) fn report() {
    let mut total = Totals::default();
    let mut games = 0;
    for height in (390..=440).step_by(5) {
        for ms in 0..=850 {
            total.play(ms, height);
            games += 1;
        }
    }
    let minutes = f64::from(total.ticks) / f64::from(60 * TICKS_PER_SECOND);
    let percent = 100. * f64::from(total.riding) / f64::from(total.ticks);
    println!("{games} first balls, {minutes:.2} minutes, {percent:.2}% on rails or in pockets");
    for (label, count) in [
        ("All rails", total.ramp + total.orbit + total.hyper),
        ("Launch ramp", total.ramp),
        ("Orbit", total.orbit),
        ("Hyperspace", total.hyper),
        ("Repeats", total.repeats),
        ("Targets", total.targets),
        ("Bumpers", total.bumpers),
    ] {
        println!(
            "{label:12} {count:7}  {:6.2}/min",
            f64::from(count) / minutes
        );
    }
}
