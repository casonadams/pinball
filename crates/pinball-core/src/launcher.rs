use crate::{
    BASE_Y, Ball, Capsule, FIELD_WIDTH, FIXTURES, HEIGHT, RADIUS, Route, Search, Side, SkillLevel,
    Surface, TICKS_PER_SECOND, TOP, TableEvent, WIDTH, distance,
};

pub const LAUNCH_X: f32 = WIDTH - 15.0;
pub const LANE_EXIT_Y: f32 = 36.0;
pub const SKILL_EXIT_Y: f32 = 340.0;
pub const SKILL_SWITCHES: [f32; 6] = [315., 301., 263.73, 191.87, 114.95, 52.6];

const BEND_RADIUS: f32 = 76.;
const LIP_X: f32 = LAUNCH_BEND.0 + 10.;
const WIRE_RADIUS: f32 = 1.5;
const INNER_RADIUS: f32 = FIELD_WIDTH - LAUNCH_BEND.0;

/// The ball and both rails follow concentric arcs around this point.
pub const LAUNCH_BEND: (f32, f32) = (LAUNCH_X - BEND_RADIUS, LANE_EXIT_Y + BEND_RADIUS);
/// One-way flap, end of the curved divider and foot of the straight rail.
pub const LAUNCH_RAIL: [(f32, f32); 3] = [
    (LIP_X + 9., TOP),
    (FIELD_WIDTH, LAUNCH_BEND.1),
    (FIELD_WIDTH, HEIGHT),
];

/// Lower end of the one-way gate where it meets the inner arc.
pub fn launch_lip() -> (f32, f32) {
    let (cx, cy) = LAUNCH_BEND;
    let x = LAUNCH_RAIL[0].0;
    (x, cy - (INNER_RADIUS.powi(2) - (x - cx).powi(2)).sqrt())
}

fn speed(charge: f32, aim: Option<Side>) -> f32 {
    // The two stops shorten a fully compressed stroke. Only the initial
    // speed changes. A nudge after the flap can still change the selection.
    const FULL: f32 = 1_019.37;
    if charge >= 1. {
        return match aim {
            Some(Side::Left) => 950.52,
            Some(Side::Right) => 983.87,
            None => FULL,
        };
    }
    // Keep the light tap and the six release windows. The spring stiffens
    // beyond the first switch, then eases into the upper-field speed range
    // at the minimum pull that clears the lip.
    const LIGHT: f32 = 0.0715 / 0.850;
    const CLEAR: f32 = 0.4225 / 0.850;
    const CREST: f32 = 873.85;
    if charge > CLEAR {
        return CREST + (FULL - CREST) * ((charge - CLEAR) / (1. - CLEAR));
    }
    let pull = charge.max(0.);
    let t = ((pull - LIGHT) / (CLEAR - LIGHT)).max(0.);
    let extra = CREST - (606. + 148. * CLEAR);
    pull.mul_add(148., 606.) + extra * t * t * (2.75 - 1.75 * t)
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
        let mut ball = Ball::at_plunger(charge, None);
        for _ in 0..2 * TICKS_PER_SECOND * crate::SUBSTEPS {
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
    pub(super) fn at_plunger(charge: f32, aim: Option<Side>) -> Self {
        Self {
            x: LAUNCH_X,
            y: BASE_Y,
            dx: 0.0,
            dy: -speed(charge, aim),
            route: Route::Launcher(None),
            contacts: 0,
            coil_reset: [0; FIXTURES.len()],
            rest: Search::default(),
            region: Search::default(),
        }
    }

    pub(super) fn advance_launcher(&mut self, level: Option<SkillLevel>, from: f32) {
        if self.y < LAUNCH_BEND.1 {
            self.follow_bend();
            if self.route == Route::Free {
                return;
            }
        } else if from < LAUNCH_BEND.1 {
            // A weak plunge has rolled back onto the straight.
            self.x = LAUNCH_X;
            self.dx = 0.;
        }
        if self.dy < 0. {
            if let Some(i) = SKILL_SWITCHES.iter().rposition(|&y| self.y <= y) {
                self.route = Route::Launcher(Some(SkillLevel::ALL[i]));
            }
        } else if self.y >= SKILL_EXIT_Y - 9.
            && let Some(level) = level
        {
            self.route = Route::Gate(level);
            self.dx = -252.;
            self.dy *= match level.return_side() {
                Side::Right => 0.6,
                Side::Left => 0.30,
            };
        }
    }

    // Gravity and free motion have already been integrated for this
    // substep. The guides take out only the radial component. Release
    // just before the apex so a marginal plunge can never balance there.
    fn follow_bend(&mut self) {
        let (cx, cy) = LAUNCH_BEND;
        let (rx, ry) = (self.x - cx, self.y - cy);
        let r = distance(rx, ry);
        let tangent = (self.dx * ry - self.dy * rx) / r;
        self.dx = tangent * ry / r;
        self.dy = -tangent * rx / r;
        if self.x <= LIP_X && tangent > 0. {
            self.route = Route::Free;
        } else {
            self.x = cx + BEND_RADIUS * rx / r;
            self.y = cy + BEND_RADIUS * ry / r;
        }
    }

    // On the field side of the one-way gate the divider is solid. Use
    // the same contact response along the wire, its bend and the flap.
    pub(super) fn bounce_launcher(&mut self) {
        let [flap, join, foot] = LAUNCH_RAIL;
        if self.x < flap.0 - RADIUS - WIRE_RADIUS {
            return;
        }
        let (cx, cy) = LAUNCH_BEND;
        let (start, end) = if self.y >= cy {
            (join, foot)
        } else {
            let (rx, ry) = (self.x - cx, self.y - cy);
            let r = distance(rx, ry);
            if r < INNER_RADIUS - RADIUS - WIRE_RADIUS {
                return;
            }
            let near = (cx + rx * INNER_RADIUS / r, cy + ry * INNER_RADIUS / r);
            let lip = launch_lip();
            if self.y < lip.1 || near.0 < flap.0 {
                (flap, lip)
            } else {
                (near, near)
            }
        };
        self.contact(
            Capsule {
                start,
                end,
                radius: WIRE_RADIUS,
            },
            Surface::Rebound { kick: 0. },
        );
    }

    pub(super) fn clear_gate(&mut self, level: SkillLevel) -> Option<TableEvent> {
        if self.x > FIELD_WIDTH - 9. {
            return None;
        }
        self.route = Route::Free;
        match level.return_side() {
            Side::Right => self.dx = -126.,
            Side::Left => {
                // A shallow deflector redirects the existing speed across
                // the lower field. Gravity takes over as soon as it clears the lip.
                let speed = distance(self.dx, self.dy);
                self.dx = -0.99 * speed;
                self.dy = -0.10 * speed;
            }
        }
        Some(TableEvent::SkillShot(level))
    }
}
