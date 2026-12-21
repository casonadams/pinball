use crate::{Ball, Capsule, Contact, FLIPPER_RADIUS, Side};

pub(super) const FLIPPER_PIVOTS: [(f32, f32); 2] = [(78.0, 430.0), (222.0, 430.0)];
// Four frames of simulation at 120 Hz. Each substep moves the tip less than a ball radius.
const TRAVEL: u8 = 4 * crate::SUBSTEPS as u8;

#[derive(Clone, Copy, Debug)]
pub struct Flipper {
    pub pivot: (f32, f32),
    pub tip: (f32, f32),
    pub raised: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bats {
    held: [bool; 2],
    lifts: [u8; 2],
    assists: [u8; 2],
}

impl Bats {
    pub(super) fn hold(&mut self, side: Side, held: bool) {
        let index = side.index();
        if self.held[index] != held {
            self.held[index] = held;
            self.assists[index] = 0;
            // Engage the spring as soon as a resting control is pressed.
            // This moves the tip 2.75 units, less than one ball radius. Further
            // input changes cannot advance the sweep without simulation time.
            if held && self.lifts[index] == 0 {
                self.lifts[index] = 1;
            }
        }
    }

    pub(super) fn settle(&mut self) {
        self.lifts = self.held.map(|held| if held { TRAVEL } else { 0 });
    }

    pub(super) fn positions(self) -> [Flipper; 2] {
        std::array::from_fn(|index| {
            let (x, y) = FLIPPER_PIVOTS[index];
            let height = 22.0 - 44.0 * f32::from(self.lifts[index]) / f32::from(TRAVEL);
            let arm = (56.0_f32.powi(2) + 22.0_f32.powi(2) - height * height).sqrt();
            Flipper {
                pivot: (x, y),
                tip: (x + [arm, -arm][index], y + height),
                raised: self.lifts[index] != 0,
            }
        })
    }

    pub(super) fn step(&mut self) {
        for (lift, held) in self.lifts.iter_mut().zip(self.held) {
            *lift = if held {
                (*lift + 1).min(TRAVEL)
            } else {
                lift.saturating_sub(1)
            };
        }
    }

    pub(super) fn collide(&mut self, ball: &mut Ball) {
        if ball.y < 390.0 {
            return;
        }
        for (index, bat) in self.positions().into_iter().enumerate() {
            let moving = self.held[index] && self.lifts[index] < TRAVEL;
            let lever = ((ball.x - bat.pivot.0).abs() / 56.0).clamp(0.0, 1.0);
            // Resolve the impact relative to the face. A late flip near the tip
            // sends the ball farther than a catch close to the pivot.
            let speed = if moving { 490.0 * lever } else { 0.0 };
            let incoming = ball.dy;
            // A sustained hold can bounce a fast return, but cannot keep
            // pumping a trapped ball indefinitely. Release to re-arm.
            let powered = !moving
                && self.held[index]
                && self.assists[index] < 3
                && ball.dx * ball.dx + incoming * incoming > 100.0_f32.powi(2);
            ball.dy += speed;
            let contact = ball.contact(
                Capsule {
                    start: bat.pivot,
                    end: bat.tip,
                    radius: FLIPPER_RADIUS,
                },
                |ny| {
                    if powered && ny < -0.25 { 320.0 } else { 0.0 }
                },
            );
            if matches!(contact, Contact::Impact) {
                self.assists[index] += u8::from(powered);
                ball.dy -= speed;
            } else {
                ball.dy = incoming;
            }
        }
    }
}
