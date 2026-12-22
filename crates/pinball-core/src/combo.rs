use crate::{Shot, TICKS_PER_SECOND};

/// The three raised routes may be linked in any order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Combo {
    lit: u8,
    pub seconds: u32,
}

impl Combo {
    pub const ROUTES: [Shot; 3] = [Shot::Orbit, Shot::LaunchRamp, Shot::Hyperspace];
    pub const AWARD: u64 = 100_000;

    pub fn includes(self, shot: Shot) -> bool {
        self.lit & (1 << shot as u8) != 0
    }

    pub fn count(self) -> u32 {
        self.lit.count_ones()
    }

    pub fn complete(self) -> bool {
        self.count() == Self::ROUTES.len() as u32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Chain {
    lit: u8,
    ticks: u32,
}

impl Chain {
    pub(super) fn status(self) -> Combo {
        Combo {
            lit: self.lit,
            seconds: self.ticks.div_ceil(TICKS_PER_SECOND),
        }
    }

    pub(super) fn tick(&mut self) {
        self.ticks = self.ticks.saturating_sub(1);
        if self.ticks == 0 {
            self.lit = 0;
        }
    }

    pub(super) fn link(&mut self, shot: Shot) -> u64 {
        if !Combo::ROUTES.contains(&shot) {
            return 0;
        }
        if self.status().complete() {
            self.lit = 0;
        }
        if self.status().includes(shot) {
            return 0;
        }
        self.lit |= 1 << shot as u8;
        if self.status().complete() {
            // Leave the three lamps lit for the celebration, or until
            // the player starts a fresh sequence.
            self.ticks = 2 * TICKS_PER_SECOND;
            Combo::AWARD
        } else {
            self.ticks = 6 * TICKS_PER_SECOND;
            0
        }
    }
}
