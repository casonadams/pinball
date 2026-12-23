//! Separate returns from presses. The player can miss the ball or
//! press again before the ball gets out of the flipper area.
use pinball_core::{CENTER_X, FLIPPER_Y, Shot, Table};

#[derive(Default)]
struct Sides([u32; 2]);

impl Sides {
    fn add(&mut self, x: f32) {
        self.0[usize::from(x >= CENTER_X)] += 1;
    }

    fn print(&self, label: &str) {
        let [left, right] = self.0;
        let share = f64::from(right) * 100. / f64::from((left + right).max(1));
        println!("{label:14} {left:7} left {right:7} right {share:5.1}% right");
    }
}

#[derive(Default)]
pub(super) struct Ball {
    route: Option<Shot>,
    arrived: bool,
    previous: Option<bool>,
    presses: u32,
    run: u32,
    longest: u32,
}

#[derive(Default)]
pub(super) struct Balance {
    approaches: Sides,
    first: Sides,
    ramp: Sides,
    orbit: Sides,
    hyper: Sides,
    pockets: Sides,
    free: Sides,
    presses: Sides,
    first_five: u32,
    used_both: u32,
    repeated: u32,
    pairs: u32,
    long_runs: u32,
}

impl Balance {
    pub fn press(&mut self, ball: &mut Ball, x: f32) {
        self.presses.add(x);
        let right = x >= CENTER_X;
        let last = ball.previous.replace(right);
        self.pairs += u32::from(last.is_some());
        if last == Some(right) {
            ball.run += 1;
            self.repeated += 1;
        } else {
            ball.run = 1;
        }
        // A long rally can hide a very one-sided opening. Count each
        // ball once, when it actually reaches its fifth press.
        ball.presses += 1;
        if ball.presses == 5 {
            self.first_five += 1;
            self.used_both += u32::from(ball.run < 5);
        }
        if ball.run == 10 && ball.longest < 10 {
            self.long_runs += 1;
        }
        ball.longest = ball.longest.max(ball.run);
    }

    pub fn observe(&mut self, ball: &mut Ball, (before, table): ((f32, f32), &Table)) {
        if let Some(shot) = table.active_shot() {
            ball.route = Some(shot);
        }
        // A return can cross either the top of the flipper area or a
        // side edge as it rolls down the inlane. Count either entry once.
        let in_reach = |(x, y): (f32, f32)| y >= FLIPPER_Y - 40. && (x - CENTER_X).abs() < 100.;
        let (x, y) = table.position();
        if y <= before.1 || in_reach(before) || !in_reach((x, y)) {
            return;
        }
        self.approaches.add(x);
        let first = !ball.arrived;
        ball.arrived = true;
        if first {
            self.first.add(x);
        }
        match ball.route.take() {
            Some(Shot::LaunchRamp) => self.ramp.add(x),
            Some(Shot::Orbit) => self.orbit.add(x),
            Some(Shot::Hyperspace) => self.hyper.add(x),
            Some(Shot::YellowWormhole | Shot::RedWormhole | Shot::GreenWormhole) => {
                self.pockets.add(x)
            }
            None if !first => self.free.add(x),
            _ => {}
        }
    }

    pub fn print(&self) {
        self.approaches.print("All approaches");
        self.first.print("First approach");
        self.ramp.print("After ramp");
        self.orbit.print("After Orbit");
        self.hyper.print("After Hyper");
        self.pockets.print("After pocket");
        self.free.print("Open field");
        self.presses.print("Presses");
        println!(
            "Both hands in the first five presses on {}/{} balls reaching five",
            self.used_both, self.first_five
        );
        println!(
            "Same hand on {}/{} consecutive pairs, {} balls with 10+ in a row",
            self.repeated, self.pairs, self.long_runs
        );
    }
}
