use crate::{Ball, Capsule, FLIPPER_RADIUS, STEP, Side, Surface};

pub const FLIPPER_Y: f32 = crate::HEIGHT - 70.0;
pub(super) const REACH: f32 = FLIPPER_Y - 40.0;
pub(super) const FLIPPER_PIVOTS: [(f32, f32); 2] = [
    (crate::CENTER_X - 72.0, FLIPPER_Y),
    (crate::CENTER_X + 72.0, FLIPPER_Y),
];
const LENGTH_SQUARED: f32 = 56.0 * 56.0 + 22.0 * 22.0;
// Four ticks at 120 Hz. Each substep moves the tip less than a ball radius.
const TRAVEL: u8 = 4 * crate::SUBSTEPS as u8;

#[derive(Clone, Copy, Debug)]
pub struct Flipper {
    pub pivot: (f32, f32),
    pub tip: (f32, f32),
    pub raised: bool,
}

impl Flipper {
    fn at(index: usize, lift: u8) -> Self {
        let (x, y) = FLIPPER_PIVOTS[index];
        let height = 22.0 - 44.0 * f32::from(lift) / f32::from(TRAVEL);
        let arm = (LENGTH_SQUARED - height * height).sqrt();
        Self {
            pivot: (x, y),
            tip: (x + [arm, -arm][index], y + height),
            raised: lift != 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bats {
    held: [bool; 2],
    lifts: [u8; 2],
}

impl Bats {
    pub(super) fn hold(&mut self, side: Side, held: bool) -> bool {
        let was_held = std::mem::replace(&mut self.held[side.index()], held);
        held && !was_held
    }

    pub(super) fn settle(&mut self) {
        self.lifts = self.held.map(|held| if held { TRAVEL } else { 0 });
    }

    pub(super) fn raised(&self) -> [bool; 2] {
        self.lifts.map(|lift| lift == TRAVEL)
    }

    pub(super) fn positions(self) -> [Flipper; 2] {
        // Show the spring engaging immediately. Only simulation time advances
        // the actual sweep, even if the control changes twice between ticks.
        std::array::from_fn(|i| Flipper::at(i, self.lifts[i].max(u8::from(self.held[i]))))
    }

    pub(super) fn step(&mut self) -> Sweep {
        let from = self.lifts;
        for (lift, held) in self.lifts.iter_mut().zip(self.held) {
            *lift = if held {
                (*lift + 1).min(TRAVEL)
            } else {
                lift.saturating_sub(1)
            };
        }
        Sweep {
            from,
            to: self.lifts,
        }
    }
}

pub(super) struct Sweep {
    from: [u8; 2],
    to: [u8; 2],
}

impl Sweep {
    pub(super) fn raised(&self) -> [bool; 2] {
        self.to.map(|lift| lift == TRAVEL)
    }

    pub(super) fn collide(self, ball: &mut Ball) {
        if ball.y < REACH {
            return;
        }
        for i in 0..FLIPPER_PIVOTS.len() {
            let bat = Flipper::at(i, self.to[i]);
            // Only the upstroke drives a shot, including the last step before
            // the arm stops. Releasing a cradle lets gravity take over.
            let surface = if self.to[i] > self.from[i] {
                let old = Flipper::at(i, self.from[i]);
                Surface::Stroke(Stroke::between(old, bat))
            } else {
                Surface::Rubber
            };
            ball.contact(
                Capsule {
                    start: bat.pivot,
                    end: bat.tip,
                    radius: FLIPPER_RADIUS,
                },
                surface,
            );
        }
    }
}

/// Velocity of the center of the tip and the signed surface speed of
/// the rubber around it. There is no motor impulse on a stationary bat.
pub(super) struct Stroke {
    velocity: (f32, f32),
    rim: f32,
}

impl Stroke {
    fn between(old: Flipper, bat: Flipper) -> Self {
        let vx = (bat.tip.0 - old.tip.0) / STEP;
        let vy = (bat.tip.1 - old.tip.1) / STEP;
        let omega = ((vx * vx + vy * vy) / LENGTH_SQUARED).sqrt();
        let direction = (bat.pivot.0 - bat.tip.0).signum();
        Self {
            velocity: (vx, vy),
            rim: direction * omega * FLIPPER_RADIUS,
        }
    }

    pub(super) fn hit(&self, ball: &mut Ball, (lever, nx, ny): (f32, f32, f32)) -> crate::Contact {
        let (vx, vy) = self.velocity;
        let face = lever * (vx * nx + vy * ny).max(0.0);
        let closing = face - (ball.dx * nx + ball.dy * ny);
        if closing <= 0.0 {
            return crate::Contact::Near;
        }
        // The rubber grips a rolling ball nearer the heel. As contact
        // shortens towards the tip, more of the sideways roll survives.
        let slip = self.rim - (ball.dy * nx - ball.dx * ny);
        let grip = 0.14 * (1.0 - 1.8 * lever * lever).max(0.0);
        let limit = 0.6 * closing.min(face);
        let traction = (grip * slip).clamp(-limit, limit);
        ball.dx += nx * closing - ny * traction;
        ball.dy += ny * closing + nx * traction;
        crate::Contact::Impact
    }
}
