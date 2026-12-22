use crate::{Ball, Capsule, FLIPPER_RADIUS, STEP, Side, Surface};

pub(super) const FLIPPER_PIVOTS: [(f32, f32); 2] = [(78.0, 430.0), (222.0, 430.0)];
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
        let arm = (56.0_f32.powi(2) + 22.0_f32.powi(2) - height * height).sqrt();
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
        if ball.y < 390.0 {
            return;
        }
        for i in 0..FLIPPER_PIVOTS.len() {
            let bat = Flipper::at(i, self.to[i]);
            // Only the upstroke drives a shot, including the last step before
            // the arm stops. Releasing a cradle lets gravity take over.
            let tip_velocity = if self.to[i] > self.from[i] {
                let old = Flipper::at(i, self.from[i]).tip;
                ((bat.tip.0 - old.0) / STEP, (bat.tip.1 - old.1) / STEP)
            } else {
                (0.0, 0.0)
            };
            ball.contact(
                Capsule {
                    start: bat.pivot,
                    end: bat.tip,
                    radius: FLIPPER_RADIUS,
                },
                Surface::Slide { tip_velocity },
            );
        }
    }
}
