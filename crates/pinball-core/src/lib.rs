mod bonuses;
mod clock;
mod fixtures;
mod flippers;
mod mission_catalog;
mod missions;
mod rules;
mod sensors;
mod shots;

pub use clock::FrameClock;
pub use fixtures::{FIXTURES, Fixture, FixtureKind, Spot, Target, TargetBank};
pub use flippers::Flipper;
use flippers::{Bats, FLIPPER_PIVOTS, Sweep};
pub use mission_catalog::{Mission, Rank};
pub use missions::MissionStatus;
pub use rules::{BallReturn, BallStatus, FuelRollover, Lane, Run, SkillLevel, Status, TableEvent};
pub use sensors::{SENSORS, Sensor};
use shots::Transit;
pub use shots::{SHOT_PATHS, Shot, ShotPath};

pub const WIDTH: f32 = 300.0;
pub const HEIGHT: f32 = 500.0;
pub const CENTER_POST: (f32, f32) = (WIDTH / 2.0, 447.0);
pub const CENTER_POST_RADIUS: f32 = 8.0;
pub const RADIUS: f32 = 6.0;
pub const LAUNCH_X: f32 = WIDTH - 24.0;
const BASE_Y: f32 = HEIGHT - 24.0;
const TOP: f32 = 20.0;
pub const TICKS_PER_SECOND: u32 = 120;
pub const FLIPPER_RADIUS: f32 = 7.0;
pub const LANE_EXIT_Y: f32 = 156.0;
pub const SKILL_SWITCHES: [f32; 6] = [225.0, 211.0, 198.0, 185.0, 173.0, 161.0];
pub const SKILL_EXIT_Y: f32 = 278.0;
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

#[derive(Clone, Copy, Debug)]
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
    rest: Rest,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Launcher(Option<SkillLevel>),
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
            Route::Launcher(level) => level,
            _ => None,
        }
    }

    pub fn active_shot(&self) -> Option<Shot> {
        match self.ball?.route {
            Route::Shot(transit) => Some(transit.path().shot),
            _ => None,
        }
    }

    pub fn launch(&mut self, charge: f32) {
        if self.rules.start_ball() {
            self.ball = Some(Ball {
                x: LAUNCH_X,
                y: BASE_Y,
                dx: 0.0,
                dy: -charge.clamp(0.0, 1.0).mul_add(350.0, 620.0),
                route: Route::Launcher(None),
                contacts: 0,
                rest: Rest::default(),
            });
        }
    }

    pub fn set_flipper(&mut self, side: Side, held: bool) {
        self.bats.hold(side, held);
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

    pub fn tick(&mut self) {
        let Some(mut ball) = self.ball else { return };
        if self.rules.tilted() {
            self.release_flippers();
        }
        for _ in 0..SUBSTEPS {
            ball.step(self.bats.step(), &mut self.rules);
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
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rest {
    anchor: (f32, f32),
    ticks: u32,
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
    fn step(&mut self, sweep: Sweep, rules: &mut Run) {
        if let Route::Shot(transit) = self.route {
            self.follow_shot(transit);
            if self.route == Route::Free && transit.path().shot == Shot::LaunchRamp {
                rules.arm_ramp_reflex();
            }
            return;
        }
        self.advance_field(rules);
        if self.route == Route::Free {
            self.free_contacts(sweep, rules);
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
        }
    }

    fn advance_field(&mut self, rules: &mut Run) {
        if self.route == Route::Free && rules.gravity_well() {
            self.pull_toward_well();
        }
        let launching = matches!(self.route, Route::Launcher(_));
        let event = self.advance();
        if launching && self.route == Route::Free {
            rules.arm_deployment();
        }
        if let Some(event) = event {
            rules.hit(event);
            if let TableEvent::Lane(Lane::Out(side)) = event
                && rules.kickback(side)
            {
                self.dx = if side == Side::Left { 165.0 } else { -165.0 };
                self.dy = -640.0;
            }
        }
    }

    fn follow_shot(&mut self, mut transit: Transit) {
        let mut position = (self.x, self.y);
        self.route = if let Some(velocity) = transit.step(&mut position, STEP) {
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
            Route::Launcher(level) => self.advance_launcher(level, previous_y),
            Route::Free => sensors::crossed((self.x, previous_y, self.y), self.dy),
            _ => None,
        };
        if self.y < TOP + RADIUS {
            self.y = TOP + RADIUS;
            self.dy = self.dy.abs() * 0.55;
        }
        self.bounce_side_rails();
        event
    }

    fn advance_launcher(
        &mut self,
        level: Option<SkillLevel>,
        previous_y: f32,
    ) -> Option<TableEvent> {
        if self.y <= LANE_EXIT_Y {
            self.route = Route::Free;
            self.dx = -105.0;
            self.dy *= 0.38;
        } else if self.dy < 0.0 {
            if let Some(index) = SKILL_SWITCHES.iter().rposition(|&y| self.y <= y) {
                self.route = Route::Launcher(Some(SkillLevel::ALL[index]));
            }
        } else if previous_y < SKILL_EXIT_Y
            && self.y >= SKILL_EXIT_Y
            && let Some(level) = level
        {
            self.route = Route::Free;
            self.x = LAUNCH_X - 27.0;
            self.dx = -235.0;
            return Some(TableEvent::SkillShot(level));
        }
        None
    }

    fn free_contacts(&mut self, sweep: Sweep, run: &mut Run) {
        if let Some(mut transit) = Transit::enter((self.x, self.y), self.dy, run.gravity_well()) {
            let path = transit.path();
            if let Some(destination) = run.wormhole_exit(path.shot) {
                transit.redirect_to(destination);
            }
            (self.x, self.y) = path.mouth;
            self.route = Route::Shot(transit);
            self.contacts = 0;
            run.hit(TableEvent::Shot(path.shot));
            return;
        }
        for fixture in FIXTURES.iter().enumerate() {
            self.fixture_contact(fixture, run);
        }
        sweep.collide(self);
    }

    fn recover_if_stuck(&mut self) {
        // Do not disturb a cradle at the flippers or a timed pocket capture.
        if self.route != Route::Free || self.y >= 390.0 {
            self.rest.ticks = 0;
            return;
        }
        let (x, y) = self.rest.anchor;
        if (self.x - x).powi(2) + (self.y - y).powi(2) > 4.0 {
            self.rest = Rest {
                anchor: (self.x, self.y),
                ticks: 0,
            };
            return;
        }
        self.rest.ticks += 1;
        if self.rest.ticks == 3 * TICKS_PER_SECOND {
            self.rest.ticks = 0;
            self.dx = if self.x < WIDTH / 2.0 { 100.0 } else { -100.0 };
            self.dy = -245.0;
        }
    }

    fn fixture_contact(&mut self, (index, fixture): (usize, &Fixture), run: &mut Run) {
        let bit = 1 << index;
        if matches!(fixture.kind, FixtureKind::Target(target) if run.target_down(target)) {
            self.contacts &= !bit;
            return;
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
                if let Some(event) = fixture.kind.event() {
                    run.hit(event);
                }
            }
            _ => {}
        }
    }

    fn bounce_side_rails(&mut self) {
        if self.x < RADIUS {
            self.x = RADIUS;
            self.dx = self.dx.abs() * 0.75;
        } else if self.x > WIDTH - RADIUS {
            self.x = WIDTH - RADIUS;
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
