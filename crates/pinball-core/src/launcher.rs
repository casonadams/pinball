use crate::{
    BASE_Y, Ball, HEIGHT, Route, Search, Side, SkillLevel, TICKS_PER_SECOND, TableEvent, WIDTH,
};

pub const LAUNCH_X: f32 = WIDTH - 15.0;
pub const LANE_EXIT_Y: f32 = 246.0;
pub const SKILL_EXIT_Y: f32 = 340.0;
pub const SKILL_SWITCHES: [f32; 6] = [315.0, 301.0, 288.0, 275.0, 263.0, 251.0];
pub const LAUNCH_RAIL: [(f32, f32); 3] = [
    (WIDTH, LANE_EXIT_Y - 20.0),
    (crate::FIELD_WIDTH, LANE_EXIT_Y),
    (crate::FIELD_WIDTH, HEIGHT),
];

// At full compression the two stops give repeatable opening shots. Only
// the initial impulse changes. The ball must still strike a target to select
// a mission, and a nudge can change that outcome.
pub(super) fn stroke(charge: f32, aim: Option<Side>) -> f32 {
    if charge < 1.0 {
        return charge;
    }
    match aim {
        Some(Side::Left) => 0.5915 / 0.850,
        Some(Side::Right) => 0.789 / 0.850,
        None => 1.0,
    }
}

fn speed(charge: f32) -> f32 {
    // The first half of the pull spans the six switches. Once the
    // ball can clear the top gate, the rest controls upper-field speed.
    let pull = charge.clamp(0.0, 1.0);
    pull.mul_add(148.0, 606.0) + (pull - 0.5).max(0.0) * 430.0
}

impl SkillLevel {
    /// The upper four switches select the cross-table chute. A short
    /// plunge uses the near chute along the right rail.
    pub fn return_side(self) -> Side {
        if matches!(self, Self::One | Self::Two) {
            Side::Right
        } else {
            Side::Left
        }
    }

    /// Preview a release using the actual plunger motion, including substep
    /// rounding at the switch thresholds. No playfield events are fired.
    pub fn for_charge(charge: f32) -> Option<Self> {
        let mut ball = Ball::at_plunger(charge);
        for _ in 0..TICKS_PER_SECOND * crate::SUBSTEPS {
            ball.advance();
            let Route::Launcher(level) = ball.route else {
                return None;
            };
            if ball.dy >= 0.0 {
                return level;
            }
        }
        None
    }
}

impl Ball {
    pub(super) fn at_plunger(charge: f32) -> Self {
        Self {
            x: LAUNCH_X,
            y: BASE_Y,
            dx: 0.0,
            dy: -speed(charge),
            route: Route::Launcher(None),
            contacts: 0,
            rest: Search::default(),
            region: Search::default(),
        }
    }

    pub(super) fn advance_launcher(&mut self, level: Option<SkillLevel>, from: f32) {
        if self.y <= LANE_EXIT_Y {
            self.route = Route::Gate(None);
            // The spring gate gives a ball just clearing the lip enough
            // speed to reach the bank instead of dropping down the middle.
            let impulse = self.dy.min(-90.0);
            self.dx = -160.0 + impulse * 0.414;
            self.dy = -136.0 + impulse * 0.633;
        } else if self.dy < 0.0 {
            if let Some(i) = SKILL_SWITCHES.iter().rposition(|&y| self.y <= y) {
                self.route = Route::Launcher(Some(SkillLevel::ALL[i]));
            }
        } else if from < SKILL_EXIT_Y - 9.0 && self.y >= SKILL_EXIT_Y - 9.0 {
            self.route = Route::Gate(level);
            self.dx = -252.0;
            self.dy *= 0.6;
        }
    }

    // The one-way gates carry the ball across the divider. Until it clears
    // the far edge, neither a nudge nor a field contact can push it back.
    pub(super) fn clear_gate(&mut self, level: Option<SkillLevel>) -> Option<TableEvent> {
        if self.x > LAUNCH_RAIL[1].0 - 9.0 {
            return None;
        }
        self.route = Route::Free;
        let level = level?;
        match level.return_side() {
            Side::Right => self.dx = -126.0,
            Side::Left => {
                // A shallow deflector redirects the existing speed across
                // the lower field. Gravity takes over as soon as it clears the lip.
                let speed = self.dx.hypot(self.dy);
                self.dx = -0.99 * speed;
                self.dy = -0.10 * speed;
            }
        }
        Some(TableEvent::SkillShot(level))
    }
}
