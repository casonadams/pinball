//! A raised shot is earned at the crest. Until then the ball can lose
//! all its forward speed, reverse and come back down the same track.
use super::{Gate, SHOT_PATHS, Shot, ShotPath, Side, Sweep};
use crate::{GRAVITY, STEP, distance};

type Point = (f32, f32);

// A rolling solid sphere accelerates at 5/7 of the gravity component
// along the rail. GRAVITY is the equivalent along the pitched playfield.
// A drop through an open gate has no rolling constraint.
const FREE_FALL: f32 = 8_820.0;
const VERTICAL: f32 = FREE_FALL * 5.0 / 7.0;

impl ShotPath {
    const SIDE_PLAY: f32 = 2.4;
    pub const RAIL_HALF_WIDTH: f32 = crate::RADIUS + Self::SIDE_PLAY;

    // Number of segments from the mouth to the highest point and its
    // height above the bed. Index zero is the mouth throughout this file.
    fn crest(&self) -> (usize, f32) {
        match self.shot {
            Shot::LaunchRamp => (10, 30.0),
            Shot::Hyperspace => (8, 19.0),
            Shot::Orbit => (11, 13.0),
            _ => (0, 0.0),
        }
    }

    pub fn point(&self, i: usize) -> Point {
        if i == 0 { self.mouth } else { self.deck[i - 1] }
    }

    // A 12-unit ball has 2.4 units of travel either side of center
    // between the ramp rails. Follow the near rail for the first bend,
    // then merge onto the centerline. Retrace that bend on a rollback.
    fn guide(&self, x: f32) -> f32 {
        if self.shot != Shot::LaunchRamp {
            return 0.;
        }
        if x < self.mouth.0 {
            -Self::SIDE_PLAY
        } else {
            Self::SIDE_PLAY
        }
    }

    fn guided_point(&self, i: usize, guide: f32) -> Point {
        let (x, y) = self.point(i);
        if i == 1 { (x + guide, y) } else { (x, y) }
    }

    /// The artwork and the rolling ball use the same height profile.
    pub fn height(&self, i: usize) -> f32 {
        let (crest, high) = self.crest();
        if i == 0 || i == self.deck.len() {
            return 0.0;
        }
        let y = self.point(i).1;
        let top = self.point(crest).1;
        if i <= crest {
            high * (self.mouth.1 - y) / (self.mouth.1 - top)
        } else {
            high * ((self.exit.1 - y) / (self.exit.1 - top)).clamp(0., 1.)
        }
    }

    /// Direction from the playfield into a recessed side pocket.
    pub fn intake(&self) -> Option<Point> {
        self.shot.is_wormhole().then(|| {
            let side = (self.mouth.0 - crate::CENTER_X).signum();
            (side * 0.5, -0.8660254)
        })
    }

    fn can_drop(&self, (ox, oy): Point, (dx, dy): Point) -> bool {
        let Some((u, v)) = self.intake() else {
            // The black hole and lit well are open on all sides.
            return true;
        };
        let forward = dx * u + dy * v;
        let across = (dx * v - dy * u).abs();
        let opening_sq = (self.radius - crate::RADIUS * 0.5).powi(2);
        if forward <= 0.
            || across > forward * 0.52
            || ox * u + oy * v >= 0.
            || ox * ox + oy * oy > opening_sq
        {
            return false;
        }
        // A fast, glancing shot can clear the far rim. Estimate the
        // crossing time along the chord and require ½ g t² of fall to
        // reach the lip. Shorter chords need a slower approach.
        const LIP_DEPTH: f32 = 1.;
        let speed_sq = dx * dx + dy * dy;
        let offset_sq = (ox * dy - oy * dx).powi(2) / speed_sq;
        let chord_sq = 4. * (opening_sq - offset_sq);
        0.5 * FREE_FALL * chord_sq >= LIP_DEPTH * speed_sq
    }

    fn entry_speed(&self, (x, y): Point, (dx, dy): Point) -> Option<f32> {
        let (ox, oy) = (x - self.mouth.0, y - self.mouth.1);
        if ox * ox + oy * oy > self.radius * self.radius {
            return None;
        }
        if self.deck.is_empty() {
            return self.can_drop((ox, oy), (dx, dy)).then_some(480.);
        }
        let (ax, ay) = self.guided_point(1, self.guide(x));
        let (u, v) = (ax - self.mouth.0, ay - self.mouth.1);
        let len = distance(u, v);
        let forward = (u * dx + v * dy) / len;
        let across = (v * dx - u * dy).abs() / len;
        // A sideways pass goes under the track. Of the shots aimed into
        // the lip, those rubbing a side wall lose more speed at entry.
        if dy >= 0.
            || oy < 0.
            || forward < 90.
            || across > 0.67 * forward
            || ox * dx + oy * dy >= 0.
        {
            return None;
        }
        let miss = (ox * dy - oy * dx) / (distance(dx, dy) * self.radius);
        Some(forward * (1. - 0.19 * miss * miss))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transit {
    index: usize,
    exit_index: usize,
    segment: usize,
    fraction: f32,
    speed: f32,
    wait: f32,
    guide: f32,
    ramp_armed: bool,
    cross_return: bool,
    drop: Option<GateDrop>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct GateDrop {
    gate: Gate,
    height: f32,
    speed: f32,
}

impl GateDrop {
    fn step(&mut self) -> Travel {
        self.speed += FREE_FALL * STEP;
        self.height -= self.speed * STEP;
        if self.height <= 0. {
            Travel::Exit(self.gate.target.velocity())
        } else {
            Travel::Moving
        }
    }
}

pub(crate) enum Travel {
    Moving,
    Crest,
    Exit(Point),
    Rollback(Point),
}

impl Transit {
    pub(crate) fn enter(position: Point, velocity: Point, gravity_well: bool) -> Option<Self> {
        SHOT_PATHS.iter().enumerate().find_map(|(index, path)| {
            if path.shot == Shot::GravityWell && !gravity_well {
                return None;
            }
            Some(Self {
                index,
                exit_index: index,
                segment: 0,
                fraction: 0.,
                speed: path.entry_speed(position, velocity)?,
                wait: path.hold,
                guide: path.guide(position.0),
                ramp_armed: false,
                // The ramp's left guide trips the return diverter for
                // shots moving left at least one unit per eight upfield.
                // Save the approach before constraining motion to the rail.
                cross_return: path.shot == Shot::LaunchRamp && velocity.0 < velocity.1 / 8.,
                drop: None,
            })
        })
    }

    pub(crate) fn path(self) -> &'static ShotPath {
        &SHOT_PATHS[self.index]
    }

    pub(crate) fn exit_path(self) -> &'static ShotPath {
        &SHOT_PATHS[self.exit_index]
    }

    pub(crate) fn descending(self) -> bool {
        self.speed < 0.
    }

    pub(crate) fn rollback_side(self) -> Option<Side> {
        if !self.descending() {
            return None;
        }
        match self.path().shot {
            Shot::LaunchRamp if self.guide > 0. => Some(Side::Left),
            Shot::Orbit => Some(Side::Left),
            Shot::LaunchRamp | Shot::Hyperspace => Some(Side::Right),
            _ => None,
        }
    }

    pub(crate) fn height(self) -> f32 {
        if let Some(drop) = self.drop {
            return drop.height;
        }
        if self.segment == 0 || self.segment > self.path().deck.len() {
            return 0.;
        }
        let a = self.path().height(self.segment - 1);
        let b = self.path().height(self.segment);
        a + (b - a) * self.fraction
    }

    pub(crate) fn redirect_to(&mut self, destination: Shot) {
        self.exit_index = SHOT_PATHS
            .iter()
            .position(|path| path.shot == destination)
            .expect("wormhole destination must have a shot path");
    }

    pub(crate) fn upcoming_gate(self, raised: [bool; 2]) -> Option<Gate> {
        if let Some(drop) = self.drop {
            return Some(drop.gate);
        }
        let path = self.path();
        if self.descending() || (path.shot == Shot::LaunchRamp && !self.ramp_armed) {
            return None;
        }
        let gate = path.shot.gate(raised, self.cross_return)?;
        let reached = self.segment.saturating_sub(1);
        let first = reached.saturating_sub(usize::from(self.fraction == 0.));
        path.deck[first..].contains(&gate.position).then_some(gate)
    }

    pub(crate) fn step(&mut self, position: &mut Point, sweep: Sweep) -> Travel {
        if let Some(drop) = &mut self.drop {
            return drop.step();
        }
        let path = self.path();
        let raised = sweep.raised();
        self.ramp_armed |= !raised[Side::Left.index()];
        if self.segment == 0 {
            self.enter_mouth(position);
        } else if self.segment > path.deck.len() {
            if self.wait > 0. {
                self.wait -= STEP;
            } else {
                let exit = self.exit_path();
                *position = exit.exit;
                return Travel::Exit(exit.velocity);
            }
        } else if let Some(gate) = self.upcoming_gate(raised)
            && *position == gate.position
            && gate.open
        {
            // The diverter commits when the ball leaves the rail. The
            // kicker below it cannot fire until the ball reaches the bed.
            self.drop = Some(GateDrop {
                gate,
                height: self.height(),
                speed: 0.,
            });
        } else {
            return self.roll(position);
        }
        Travel::Moving
    }

    fn enter_mouth(&mut self, position: &mut Point) {
        let lip = self.path().mouth;
        let (dx, dy) = (lip.0 - position.0, lip.1 - position.1);
        let remaining = distance(dx, dy);
        let travel = self.speed * STEP;
        if remaining <= travel {
            *position = lip;
            self.segment = 1;
        } else {
            position.0 += dx * (travel / remaining);
            position.1 += dy * (travel / remaining);
        }
    }

    fn roll(&mut self, position: &mut Point) -> Travel {
        let path = self.path();
        let a = path.guided_point(self.segment - 1, self.guide);
        let b = path.guided_point(self.segment, self.guide);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let dz = path.height(self.segment) - path.height(self.segment - 1);
        let length = distance(distance(dx, dy), dz);
        // Project gravity onto the 3D rail. Rolling resistance always
        // opposes motion, including after the speed changes sign.
        let drag = if self.segment > path.crest().0 {
            1.25
        } else {
            0.12
        };
        self.speed += ((GRAVITY * dy - VERTICAL * dz) / length - drag * self.speed) * STEP;
        self.fraction += self.speed * STEP / length;
        if self.fraction >= 1. {
            *position = b;
            self.segment += 1;
            self.fraction = 0.;
            if self.segment - 1 == path.crest().0 {
                return Travel::Crest;
            }
        } else if self.fraction <= 0. && self.descending() {
            *position = a;
            self.segment -= 1;
            self.fraction = 1.;
            if self.segment == 0 {
                return Travel::Rollback((dx * self.speed / length, dy * self.speed / length));
            }
        } else {
            *position = (a.0 + dx * self.fraction, a.1 + dy * self.fraction);
        }
        Travel::Moving
    }
}
