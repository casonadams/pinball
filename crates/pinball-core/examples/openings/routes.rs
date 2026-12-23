//! Run the same flipper controller through the first drain or 60 seconds,
//! even if a mission finishes. Normalize contacts by actual time in play.
use super::{Player, balance};
use pinball_core::{FIELD_WIDTH, HEIGHT, Shot, TICKS_PER_SECOND, Table, TableEvent, TargetBank};

#[derive(Default)]
struct Totals {
    balance: balance::Balance,
    ticks: u32,
    riding: u32,
    lifts: u32,
    ramp: u32,
    orbit: u32,
    hyper: u32,
    repeats: u32,
    pockets: Vec<Pockets>,
    rail_entries: u32,
    targets: u32,
    bumpers: u32,
    fuel_switches: u32,
    fuel_increases: u32,
    ramp_gains: u32,
    low_ramps: u32,
    low_fills: u32,
    ran_dry: u32,
    corner_balls: u32,
    corner_shots: u32,
    right_hazards: u32,
    distances: Vec<f32>,
}

// A table can have a low overall rate and still trap players in a streak.
// Record intervals separately for each ball, including balls with no visits.
#[derive(Default)]
struct Pockets {
    count: u32,
    last: Option<u32>,
    quick_pairs: u32,
    run: u32,
    longest: u32,
}

impl Pockets {
    fn enter(&mut self, tick: u32) {
        self.count += 1;
        let previous = self.last.replace(tick);
        if previous.is_some_and(|at| tick - at <= 3 * TICKS_PER_SECOND) {
            self.run += 1;
            self.quick_pairs += 1;
        } else {
            self.run = 1;
        }
        self.longest = self.longest.max(self.run);
    }
}

fn report_pockets(balls: &mut [Pockets]) {
    balls.sort_unstable_by_key(|p| p.count);
    let n = balls.len();
    let none = balls.partition_point(|p| p.count == 0);
    let single = balls.partition_point(|p| p.count <= 1) - none;
    let median = balls[n / 2].count;
    let p95 = balls[(n * 95).div_ceil(100) - 1].count;
    let max = balls[n - 1].count;
    let pairs: u32 = balls.iter().map(|p| p.quick_pairs).sum();
    let frequent = balls.iter().filter(|p| p.longest >= 4).count();
    println!(
        "Numbered pockets per ball: zero {none}, one {single}, median {median}, p95 {p95}, max {max}"
    );
    println!("Gaps up to 3 s: {pairs} pairs, {frequent} balls with a run of at least four");
}

// Track the first uninterrupted ascent above the bats after a press.
// Flat switches and spinners allow a shot to continue up the table.
#[derive(Default)]
struct Ascent {
    pressed: Option<u32>,
    distance: Option<f32>,
}

impl Ascent {
    fn cross(&mut self, tick: u32, (before, height): (f32, f32)) {
        // Only count a shot if it got clear of the bats within 26 ticks.
        if before <= 44. && height > 44. && self.pressed.is_some_and(|at| tick - at < 26) {
            self.distance = Some(height);
            self.pressed = None;
        }
    }

    fn sample(&mut self, height: f32, contact: bool) -> Option<f32> {
        let best = self.distance.as_mut()?;
        let descending = height < *best;
        *best = height.max(*best);
        if contact || descending {
            return self.distance.take();
        }
        None
    }
}

// Count visits once per flip, but keep every red plate hit in a bank shot.
// A forced ride ends the attempt so its exit cannot earn a visit.
#[derive(Default)]
struct UpperRight {
    tracking: bool,
    counted: bool,
    shots: u32,
    plates: u32,
}

impl UpperRight {
    fn press(&mut self) {
        self.tracking = true;
        self.counted = false;
    }

    fn observe(&mut self, table: &Table, event: Option<TableEvent>) {
        if table.active_shot().is_some() || table.recovering() {
            self.tracking = false;
        }
        if !self.tracking {
            return;
        }
        let (x, y) = table.position();
        if !self.counted && x > FIELD_WIDTH * 0.75 && y < HEIGHT * 0.25 {
            self.shots += 1;
            self.counted = true;
        }
        if matches!(event, Some(TableEvent::Target(t)) if t.bank == TargetBank::RightHazard) {
            self.plates += 1;
        }
    }
}

impl Totals {
    fn play(&mut self, ms: u32, mut player: Player) {
        let mut ball = balance::Ball::default();
        self.pockets.push(Pockets::default());
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        let mut previous = None;
        let mut ascent = Ascent::default();
        let mut corner = UpperRight::default();
        let mut fuel = table.status().fuel_seconds;
        let mut empty = false;
        for tick in 0..60 * TICKS_PER_SECOND {
            let start = table.position();
            let before = player.pivot - start.1;
            let free = table.active_shot().is_none() && !table.recovering();
            if tick % 2 == 0 && player.react(&mut table, tick) && free {
                ascent.pressed = Some(tick);
                corner.press();
                self.balance.press(&mut ball, table.position().0);
            }
            let event = table.tick();
            if !table.is_live() {
                break;
            }
            self.ticks += 1;
            let remaining = table.status().fuel_seconds;
            self.observe_fuel(event, (fuel, remaining));
            fuel = remaining;
            empty |= fuel == 0;
            let height = player.pivot - table.position().1;
            let current = table.active_shot();
            corner.observe(&table, event);
            if free {
                ascent.cross(tick, (before, height));
                self.lifts += u32::from(table.recovering());
                self.balance.observe(&mut ball, (start, &table));
            }
            self.track(current, free);
            let contact = self.contact(event, &mut previous);
            if let Some(distance) = ascent.sample(height, contact || current.is_some()) {
                self.distances.push(distance);
            }
        }
        self.ran_dry += u32::from(empty);
        self.corner_balls += u32::from(corner.shots != 0);
        self.corner_shots += corner.shots;
        self.right_hazards += corner.plates;
    }

    fn observe_fuel(&mut self, event: Option<TableEvent>, (before, after): (u32, u32)) {
        if event == Some(TableEvent::Shot(Shot::LaunchRamp)) {
            self.ramp_gains += u32::from(after > before);
            if before <= 11 {
                self.low_ramps += 1;
                self.low_fills += u32::from(after == 33);
            }
        }
        if matches!(event, Some(TableEvent::Refuel(_))) {
            self.fuel_switches += 1;
            // Count gains the player can see on the whole-second clock.
            self.fuel_increases += u32::from(after > before);
        }
    }

    fn track(&mut self, current: Option<Shot>, just_entered: bool) {
        self.riding += u32::from(current.is_some());
        if just_entered
            && matches!(
                current,
                Some(Shot::LaunchRamp | Shot::Orbit | Shot::Hyperspace)
            )
        {
            self.rail_entries += 1;
        }
    }

    fn contact(&mut self, event: Option<TableEvent>, previous: &mut Option<Shot>) -> bool {
        // A rollover, sling or spinner on the return isn't a new aim.
        // A different shot, bumper or target breaks the streak.
        match event {
            Some(TableEvent::Shot(shot)) => {
                match shot {
                    Shot::LaunchRamp => self.ramp += 1,
                    Shot::Orbit => self.orbit += 1,
                    Shot::Hyperspace => self.hyper += 1,
                    Shot::YellowWormhole | Shot::RedWormhole | Shot::GreenWormhole => {
                        self.pockets.last_mut().unwrap().enter(self.ticks);
                        *previous = None;
                        return true;
                    }
                    _ => {
                        *previous = None;
                        return true;
                    }
                }
                self.repeats += u32::from(previous.replace(shot) == Some(shot));
            }
            Some(TableEvent::Target(_)) => {
                self.targets += 1;
                *previous = None;
            }
            Some(
                TableEvent::AttackBumper | TableEvent::SatelliteBumper | TableEvent::LaunchBumper,
            ) => {
                self.bumpers += 1;
                *previous = None;
            }
            Some(TableEvent::Slingshot) => {}
            _ => return false,
        }
        true
    }
}

pub(super) fn varied(full: bool) {
    let mut total = Totals::default();
    for height in (390..=440).step_by(5) {
        for seed in (0..=850).step_by(if full { 8 } else { 1 }) {
            let pull = if full { 850 } else { seed };
            total.play(pull, Player::new(seed, height));
        }
    }
    print_results(total);
}

pub(super) fn steady() {
    let mut total = Totals::default();
    for height in 390..=440 {
        for ms in (0..=850).step_by(17) {
            let mut player = Player::new(ms, height);
            player.random = None;
            total.play(ms, player);
        }
    }
    print_results(total);
}

fn print_results(mut total: Totals) {
    let games = total.pockets.len();
    let minutes = f64::from(total.ticks) / f64::from(60 * TICKS_PER_SECOND);
    let percent = 100. * f64::from(total.riding) / f64::from(total.ticks);
    println!("{games} first balls, {minutes:.2} minutes, {percent:.2}% on rails or in pockets");
    println!("Automatic lifts: {}", total.lifts);
    println!(
        "Upper right after a flip: {} shots on {} balls, {} red target hits",
        total.corner_shots, total.corner_balls, total.right_hazards
    );
    println!(
        "Fuel: {} of {} switch crossings raised the timer, {} balls ran dry at least once",
        total.fuel_increases, total.fuel_switches, total.ran_dry
    );
    println!(
        "Ramp: {} of {} raised the timer, {} of {} low or empty tanks filled at the crest",
        total.ramp_gains, total.ramp, total.low_fills, total.low_ramps
    );
    let distances = &mut total.distances;
    distances.sort_unstable_by(f32::total_cmp);
    let shots = distances.len();
    let median = distances[shots / 2];
    let long = distances.iter().filter(|&&d| d >= 200.).count();
    let upper = Table::default().flippers()[0].pivot.1 - HEIGHT / 3.;
    let top = distances.iter().filter(|&&d| d >= upper).count();
    println!(
        "{shots} ascents, median {median:.1} units above pivot, {long} to 200, {top} to top third"
    );
    for (label, count) in [
        (
            "Pockets 1-3",
            total.pockets.iter().map(|p| p.count).sum::<u32>(),
        ),
        ("Rail entries", total.rail_entries),
        ("Rail awards", total.ramp + total.orbit + total.hyper),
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
    report_pockets(&mut total.pockets);
    total.balance.print();
}
