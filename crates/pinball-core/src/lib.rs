mod bonuses;
mod clock;
mod combo;
mod fixtures;
mod flippers;
mod launcher;
mod mission_catalog;
mod missions;
mod rules;
mod search;
mod sensors;
mod shots;

pub use bonuses::HyperspaceAward;
pub use clock::FrameClock;
pub use combo::Combo;
pub use fixtures::{FIXTURES, Fixture, FixtureKind, SLING_BACKS, Spot, Target, TargetBank};
pub use flippers::Flipper;
use flippers::{Bats, FLIPPER_PIVOTS, Sweep};
pub use launcher::{LANE_EXIT_Y, LAUNCH_RAIL, LAUNCH_X, SKILL_EXIT_Y, SKILL_SWITCHES};
pub use mission_catalog::{Mission, Rank};
pub use missions::MissionStatus;
pub use rules::{BallReturn, BallStatus, FuelRollover, Lane, Run, SkillLevel, Status, TableEvent};
use search::Search;
pub use sensors::{SENSORS, Sensor};
use shots::Transit;
pub use shots::{Gate, GateTarget, HYPER_GATE, ORBIT_GATE, RAMP_GATE, SHOT_PATHS, Shot, ShotPath};

// Keep the flipper centerline fixed. Orbit now has a bankable wing to
// the left, and the raised return has its own lane beyond the shooter.
const SHOOTER_WALL: f32 = 300.0;
pub const CENTER_X: f32 = SHOOTER_WALL / 2.0;
pub const WING: f32 = 22.0;
pub const WIDTH: f32 = SHOOTER_WALL + 2.0 * WING;
pub const LEFT_RAIL: [(f32, f32); 2] = [(-WING, 178.0), (0.0, 293.0)];
pub const HEIGHT: f32 = 500.0;
pub const CENTER_POST: (f32, f32) = (CENTER_X, 447.0);
pub const CENTER_POST_RADIUS: f32 = 8.0;
pub const RADIUS: f32 = 6.0;
const BASE_Y: f32 = HEIGHT - 24.0;
const TOP: f32 = 20.0;
pub const TICKS_PER_SECOND: u32 = 120;
pub const FLIPPER_RADIUS: f32 = 7.0;
pub const REENTRY_LANES: [(f32, f32); 3] = [(139.0, 54.0), (199.0, 54.0), (250.0, 54.0)];
pub const REENTRY_HALF_WIDTH: f32 = 12.0;
const _: () = assert!(FIXTURES.len() <= u64::BITS as usize);
const SUBSTEPS: u32 = 4;
const STEP: f32 = 1.0 / (TICKS_PER_SECOND * SUBSTEPS) as f32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nudge {
    Left,
    Right,
    Up,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Table {
    ball: Option<Ball>,
    bats: Bats,
    rules: Run,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ball {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    route: Route,
    contacts: u64,
    rest: Search,
    region: Search,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Launcher(Option<SkillLevel>),
    Gate(Option<SkillLevel>),
    Recall,
    Free,
    Shot(Transit),
}

impl Table {
    pub fn position(&self) -> (f32, f32) {
        self.ball.map_or((LAUNCH_X, BASE_Y), |b| (b.x, b.y))
    }

    pub fn is_live(&self) -> bool {
        self.ball.is_some()
    }

    pub fn status(&self) -> Status {
        self.rules.status()
    }

    pub fn guides(&self, event: TableEvent) -> bool {
        self.rules.guides(event)
    }

    pub fn target_lit(&self, target: Target) -> bool {
        self.rules.lit(target)
    }

    pub fn skill_level(&self) -> Option<SkillLevel> {
        match self.ball?.route {
            Route::Launcher(level) | Route::Gate(level) => level,
            _ => None,
        }
    }

    pub fn recovering(&self) -> bool {
        matches!(
            self.ball,
            Some(Ball {
                route: Route::Recall,
                ..
            })
        )
    }

    pub fn active_shot(&self) -> Option<Shot> {
        match self.ball?.route {
            Route::Shot(transit) => Some(transit.path().shot),
            _ => None,
        }
    }

    /// The next gate a flipper can still divert during this shot.
    pub fn upcoming_gate(&self) -> Option<Gate> {
        match self.ball?.route {
            Route::Shot(transit) => transit.upcoming_gate(self.bats.raised()),
            _ => None,
        }
    }

    /// A single held flipper selects one of the two shorter plunger stops.
    /// The center setting is the normal, unrestricted stroke.
    pub fn launch_aim(&self) -> Option<Side> {
        match self.bats.positions().map(|bat| bat.raised) {
            [true, false] => Some(Side::Left),
            [false, true] => Some(Side::Right),
            _ => None,
        }
    }

    pub fn launch(&mut self, charge: f32) {
        if self.rules.start_ball() {
            self.ball = Some(Ball::at_plunger(launcher::stroke(
                charge,
                self.launch_aim(),
            )));
        }
    }

    pub fn set_flipper(&mut self, side: Side, held: bool) {
        if self.bats.hold(side, held) {
            self.rules.shift_lanes(side);
        }
        if !self.is_live() {
            self.bats.settle();
        }
    }

    pub fn release_flippers(&mut self) {
        self.bats = Bats::default();
    }

    pub fn flippers(&self) -> [Flipper; 2] {
        if self.is_live() && self.rules.tilted() {
            Bats::default().positions()
        } else {
            self.bats.positions()
        }
    }

    pub fn nudge(&mut self, direction: Nudge) {
        let Some(ball) = self.ball.as_mut().filter(|ball| ball.route == Route::Free) else {
            return;
        };
        if !self.rules.nudge() {
            return;
        }
        match direction {
            Nudge::Left => ball.dx -= 65.0,
            Nudge::Right => ball.dx += 65.0,
            Nudge::Up => ball.dy -= 85.0,
        }
    }

    /// Advance one fixed step. All contacts are applied in order. Return
    /// the most recent switch or impact for synchronized light and sound.
    pub fn tick(&mut self) -> Option<TableEvent> {
        let mut ball = self.ball?;
        let mut last = None;
        if self.rules.tilted() {
            self.release_flippers();
        }
        for _ in 0..SUBSTEPS {
            last = ball.step(self.bats.step(), &mut self.rules).or(last);
        }
        if ball.y < HEIGHT + RADIUS {
            ball.recover_if_stuck();
            self.ball = Some(ball);
            self.rules.tick();
        } else {
            self.ball = None;
            self.bats.settle();
            self.rules.drain();
        }
        last
    }
}

struct Capsule {
    start: (f32, f32),
    end: (f32, f32),
    radius: f32,
}

enum Surface {
    Rebound { kick: f32 },
    Slide { tip_velocity: (f32, f32) },
}

impl Ball {
    fn step(&mut self, sweep: Sweep, rules: &mut Run) -> Option<TableEvent> {
        if self.route == Route::Recall {
            self.recall();
            return None;
        }
        if let Route::Shot(transit) = self.route {
            self.follow_shot(transit, sweep);
            if self.route == Route::Free && transit.path().shot == Shot::LaunchRamp {
                rules.arm_ramp_reflex();
            }
            return None;
        }
        let event = self.advance_field(rules);
        if self.route != Route::Free {
            return event;
        }
        let contact = self.free_contacts(sweep, rules);
        if rules.center_post() {
            self.contact(
                Capsule {
                    start: CENTER_POST,
                    end: CENTER_POST,
                    radius: CENTER_POST_RADIUS,
                },
                Surface::Rebound { kick: 160.0 },
            );
        }
        contact.or(event)
    }

    fn advance_field(&mut self, rules: &mut Run) -> Option<TableEvent> {
        if self.route == Route::Free && rules.gravity_well() {
            self.pull_toward_well();
        }
        let launching = matches!(self.route, Route::Gate(_));
        let event = self.advance();
        if launching && self.route == Route::Free {
            rules.arm_deployment();
        }
        if let Some(event) = event {
            rules.hit(event);
            if let TableEvent::Lane(Lane::Out(side)) = event
                && rules.kickback(side)
            {
                self.dx = if side == Side::Left { 26.0 } else { -26.0 };
                self.dy = -640.0;
            }
        }
        event
    }

    fn follow_shot(&mut self, mut transit: Transit, sweep: Sweep) {
        let mut position = (self.x, self.y);
        self.route = if let Some(velocity) = transit.step(&mut position, sweep) {
            (self.dx, self.dy) = velocity;
            Route::Free
        } else {
            Route::Shot(transit)
        };
        (self.x, self.y) = position;
    }

    fn pull_toward_well(&mut self) {
        const RADIUS: f32 = 62.0;
        const PULL: f32 = 2_400.0;
        const DRAG: f32 = 3.0;
        let (cx, cy) = shots::GRAVITY_WELL_MOUTH;
        let (x, y) = (cx - self.x, cy - self.y);
        let distance_squared = x * x + y * y;
        if distance_squared >= RADIUS * RADIUS {
            return;
        }
        let pull = PULL / distance_squared.sqrt().max(1.0);
        self.dx += (pull * x - DRAG * self.dx) * STEP;
        self.dy += (pull * y - DRAG * self.dy) * STEP;
    }

    fn advance(&mut self) -> Option<TableEvent> {
        let previous_y = self.y;
        self.dx = self.dx.clamp(-1100.0, 1100.0);
        self.dy = (self.dy + 720.0 * STEP).clamp(-1100.0, 1100.0);
        self.x += self.dx * STEP;
        self.y += self.dy * STEP;
        let event = match self.route {
            Route::Launcher(level) => {
                self.advance_launcher(level, previous_y);
                None
            }
            Route::Gate(level) => self.clear_gate(level),
            Route::Free => sensors::crossed((self.x, previous_y, self.y), self.dy),
            _ => None,
        };
        if self.y < TOP + RADIUS {
            self.y = TOP + RADIUS;
            self.dy = self.dy.abs() * 0.55;
        }
        self.bounce_side_rails();
        if self.route == Route::Free && self.x > LAUNCH_RAIL[1].0 - RADIUS - 2.0 {
            for rail in LAUNCH_RAIL.windows(2) {
                self.contact(
                    Capsule {
                        start: rail[0],
                        end: rail[1],
                        radius: 1.5,
                    },
                    Surface::Rebound { kick: 0.0 },
                );
            }
        }
        event
    }

    fn free_contacts(&mut self, sweep: Sweep, run: &mut Run) -> Option<TableEvent> {
        if let Some(mut transit) =
            Transit::enter((self.x, self.y), (self.dx, self.dy), run.gravity_well())
        {
            let path = transit.path();
            if let Some(destination) = run.wormhole_exit(path.shot) {
                transit.redirect_to(destination);
            }
            self.route = Route::Shot(transit);
            self.contacts = 0;
            let event = TableEvent::Shot(path.shot);
            run.hit(event);
            return Some(event);
        }
        let mut impact = None;
        for fixture in FIXTURES.iter().enumerate() {
            if let Some(event) = self.fixture_contact(fixture, run) {
                run.hit(event);
                impact = Some(event);
            }
        }
        sweep.collide(self);
        impact
    }

    fn fixture_contact(
        &mut self,
        (index, fixture): (usize, &Fixture),
        run: &Run,
    ) -> Option<TableEvent> {
        let bit = 1 << index;
        if matches!(fixture.kind, FixtureKind::Target(target) if run.target_down(target)) {
            self.contacts &= !bit;
            return None;
        }
        let fresh = self.contacts & bit == 0;
        let shape = Capsule {
            start: fixture.start,
            end: fixture.end,
            radius: fixture.radius,
        };
        let surface = match fixture.kind {
            // The inlane guides meet the flipper pivots. A return sliding
            // down a held bat must also settle at that joint.
            FixtureKind::Guide => Surface::Slide {
                tip_velocity: (0.0, 0.0),
            },
            kind => Surface::Rebound {
                kick: if fresh { kind.kick() } else { 0.0 },
            },
        };
        match self.contact(shape, surface) {
            Contact::Clear => self.contacts &= !bit,
            Contact::Impact if fresh => {
                self.contacts |= bit;
                return fixture.kind.event();
            }
            _ => {}
        }
        None
    }

    fn bounce_side_rails(&mut self) {
        let [start, end] = LEFT_RAIL;
        if self.x < RADIUS && self.y > start.1 - RADIUS && self.y < end.1 + RADIUS {
            self.contact(
                Capsule {
                    start,
                    end,
                    radius: 0.0,
                },
                Surface::Rebound { kick: 0.0 },
            );
        }
        let left = if self.y >= end.1 { end.0 } else { start.0 };
        if self.x < left + RADIUS {
            self.x = left + RADIUS;
            self.dx = self.dx.abs() * 0.75;
        } else if self.x > SHOOTER_WALL - RADIUS {
            self.x = SHOOTER_WALL - RADIUS;
            self.dx = -self.dx.abs() * 0.75;
        }
    }

    fn contact(&mut self, Capsule { start, end, radius }: Capsule, surface: Surface) -> Contact {
        let (ax, ay) = start;
        let (sx, sy) = (end.0 - ax, end.1 - ay);
        let len_squared = sx * sx + sy * sy;
        let t = if len_squared > 0.0 {
            (((self.x - ax) * sx + (self.y - ay) * sy) / len_squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (ox, oy) = (self.x - (ax + sx * t), self.y - (ay + sy * t));
        let reach = RADIUS + radius;
        let distance = ox * ox + oy * oy;
        if distance >= reach * reach {
            return if distance < (reach + 1.0).powi(2) {
                Contact::Near
            } else {
                Contact::Clear
            };
        }
        let (nx, ny) = contact_normal((ox, oy), (sx, sy));
        self.x = ax + sx * t + nx * reach;
        self.y = ay + sy * t + ny * reach;
        let inbound = self.dx * nx + self.dy * ny;
        let speed = match surface {
            Surface::Rebound { kick } if inbound < 0.0 => kick - inbound * 1.65,
            Surface::Rebound { .. } => 0.0,
            Surface::Slide {
                tip_velocity: (vx, vy),
            } => {
                // Match the outward speed of the face at the contact point.
                // A still face only stops penetration, preserving the roll.
                let face_speed = t * (vx * nx + vy * ny).max(0.0);
                face_speed - inbound
            }
        };
        if speed > 0.0 {
            self.dx += nx * speed;
            self.dy += ny * speed;
            Contact::Impact
        } else {
            Contact::Near
        }
    }
}

enum Contact {
    Clear,
    Near,
    Impact,
}

// Platform hypot implementations round differently on the same ramp.
// Table distances are bounded. Accumulate both products in f64 and round
// only the result to keep the native and browser paths bit-identical.
fn distance(x: f32, y: f32) -> f32 {
    let (x, y) = (f64::from(x), f64::from(y));
    (x * x + y * y).sqrt() as f32
}

fn contact_normal((ox, oy): (f32, f32), (sx, sy): (f32, f32)) -> (f32, f32) {
    let length = distance(ox, oy);
    if length > f32::EPSILON {
        (ox / length, oy / length)
    } else if sx != 0.0 || sy != 0.0 {
        let length = distance(sx, sy);
        (
            sy * if sx < 0.0 { -1.0 } else { 1.0 } / length,
            -sx.abs() / length,
        )
    } else {
        (0.0, -1.0)
    }
}
