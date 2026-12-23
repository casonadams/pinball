//! One recommendation for the shot from a catch. The HUD and the marks on
//! the table share it. The timing only ever drives a copy of the live ball.
use pinball_core::{
    BallStatus, GateTarget, MissionGoal as Goal, MissionStatus, Rank, Shot, Side, Spot, Status,
    Target, TargetBank,
};

pub const HINGE: u32 = 40;
pub const BLUE: u32 = 64;
pub const TIP: u32 = 81;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Aim {
    pub roll: u32,
    pub mark: &'static str,
    pub hint: &'static str,
}

const fn aim(roll: u32, mark: &'static str, hint: &'static str) -> Aim {
    Aim { roll, mark, hint }
}

const RAMP: Aim = aim(
    BLUE,
    "Blue mark",
    "Release, then flip on blue for the ramp.",
);
const ORBIT: Aim = aim(
    TIP,
    "Green tip",
    "Release, then flip at the green tip and hold.",
);
const HYPER: Aim = aim(
    TIP,
    "Purple tip",
    "Release, then flip at the purple tip for Hyper.",
);
const TO_LEFT: Aim = aim(TIP, "Green tip", "Green tip, then hold left on Orbit.");
const TO_RIGHT: Aim = aim(
    TIP,
    "Purple tip",
    "Purple tip, then hold right to switch sides.",
);
const REFILL: Aim = aim(
    BLUE,
    "Blue mark",
    "Flip on blue. The ramp spinner fills the tank.",
);
pub const LEFT_HOLE: Aim = aim(52, "Past yellow", "Flip past yellow for the black hole.");
pub const RIGHT_HOLE: Aim = aim(71, "Past blue", "Flip past blue for the black hole.");
pub const LEFT_WARP: Aim = aim(56, "Before blue", "Flip before blue for Space Warp.");
pub const RIGHT_WARP: Aim = aim(70, "Past blue", "Flip past blue for Space Warp.");
pub const RIGHT_FLAG: Aim = aim(46, "Past red", "Flip past red through the orange flag.");
pub const RIGHT_LANE: Aim = aim(
    54,
    "Before blue",
    "Flip before blue for the right lane. Catch left.",
);

// A third of a tank leaves time to catch, aim and retry a missed shot.
pub fn needs_fuel(s: Status) -> bool {
    matches!(s.ball, BallStatus::Live(_)) && !s.tilt_active() && s.fuel_seconds <= 11
}

pub fn aim_at_spinner(s: Status) -> bool {
    !s.gravity_well && (needs_fuel(s) || s.goal() == Some(Goal::Refuel))
}

pub fn from_catch(side: Side, s: Status) -> Aim {
    if s.gravity_well {
        return aim(
            BLUE,
            "Blue mark",
            "Clear the well first. Flip on blue and catch right.",
        );
    }
    if aim_at_spinner(s) {
        return REFILL;
    }
    if side == Side::Right && via_red_exit(s) {
        return aim(
            BLUE,
            "Blue mark",
            "Flip on blue, then hold both to set up Hyper.",
        );
    }
    if let Some(gate) = s.suggested_gate() {
        return gate_shot(side, gate, s.goal());
    }
    if s.goal() == Some(Goal::LaunchBank) {
        return launch_lane(side, s.next_lane());
    }
    if matches!(s.mission, MissionStatus::Complete { .. })
        && matches!(s.rank, Rank::Admiral | Rank::FleetAdmiral)
        && side == Side::Right
    {
        return aim(
            BLUE,
            "Blue mark",
            "Flip on blue, then hold left alone for Maelstrom.",
        );
    }
    match side {
        Side::Left => from_left(s),
        Side::Right => from_right(s),
    }
}

// Without the multiplier plates the Orbit bank can no longer feed the
// left flipper. The red exit still sets up a shot at Hyperspace.
pub fn via_red_exit(s: Status) -> bool {
    matches!(s.goal(), Some(Goal::Shot(Shot::Hyperspace)))
        && [Spot::Top, Spot::Middle, Spot::Bottom]
            .into_iter()
            .all(|spot| {
                s.target_down(Target {
                    bank: TargetBank::Multiplier,
                    spot,
                })
            })
}

fn gate_shot(side: Side, gate: GateTarget, goal: Option<Goal>) -> Aim {
    match (side, gate) {
        (Side::Right, GateTarget::UpperLanes) => {
            let hint = match goal {
                Some(Goal::Bank(TargetBank::Booster)) => {
                    "Tap at the green tip. Both down for the top pink."
                }
                _ => "Tap at the green tip. Both down for the far lanes.",
            };
            aim(TIP, "Green tip", hint)
        }
        (Side::Left, GateTarget::LeftHazard) => aim(
            TIP,
            "Purple tip",
            "Tap at the purple tip. Both down for left hazards.",
        ),
        (Side::Right, GateTarget::RightHazard) => {
            let hint = match goal {
                Some(Goal::LaunchBank | Goal::AnyLane) => "Flip on blue, then hold both for lanes.",
                _ => "Flip on blue, then hold both for red targets.",
            };
            aim(BLUE, "Blue mark", hint)
        }
        (Side::Right, GateTarget::Mission) => aim(
            BLUE,
            "Blue mark",
            "Flip on blue, then hold left alone for orange.",
        ),
        (Side::Right, GateTarget::Multiplier | GateTarget::Refuel | GateTarget::LeftHazard) => {
            TO_LEFT
        }
        (Side::Right, GateTarget::LeftReturn) => aim(
            BLUE,
            "Blue mark",
            "Flip on blue. Tap to switch sides or hold right.",
        ),
        (Side::Left, GateTarget::LeftReturn) => RAMP,
        (Side::Left, _) => TO_RIGHT,
    }
}

// The red ramp exit covers the left lane. Aim directly at either
// remaining switch from the flipper holding the ball.
fn launch_lane(side: Side, next: Option<Spot>) -> Aim {
    match (side, next) {
        (Side::Left, Some(Spot::Middle)) => aim(
            70,
            "Past blue",
            "Flip past blue for the middle launch lane.",
        ),
        (Side::Right, Some(Spot::Middle)) => aim(
            56,
            "Before blue",
            "Flip before blue for the middle launch lane.",
        ),
        (Side::Left, _) => aim(
            71,
            "Past blue",
            "Flip past blue for the right lane. Catch right.",
        ),
        (Side::Right, _) => RIGHT_LANE,
    }
}

fn from_left(s: Status) -> Aim {
    match s.goal() {
        Some(Goal::Shot(Shot::BlackHole)) => return LEFT_HOLE,
        Some(Goal::SpaceWarp) => return LEFT_WARP,
        Some(Goal::Spin) => {
            return aim(
                TIP,
                "Purple tip",
                "Flip at the purple tip through the flag.",
            );
        }
        _ => {}
    }
    if s.bonus_lane_lit {
        return aim(
            TIP,
            "Purple tip",
            "Purple tip, then hold right for the bonus.",
        );
    }
    if s.guides_shot(Shot::Orbit) {
        return TO_RIGHT;
    }
    if s.guides_shot(Shot::LaunchRamp) {
        return RAMP;
    }
    if s.guides_shot(Shot::YellowWormhole) {
        return aim(
            HINGE,
            "Yellow",
            "Flip on yellow near the hinge for pocket 1.",
        );
    }
    if s.guides_shot(Shot::GreenWormhole) {
        return aim(45, "Past yellow", "Flip just past yellow for pocket 3.");
    }
    if s.guides_shot(Shot::RedWormhole) {
        return aim(
            TIP,
            "Purple tip",
            "Purple tip, then hold right to set up pocket 2.",
        );
    }
    match s.goal() {
        Some(Goal::Shot(Shot::Hyperspace)) => HYPER,
        Some(Goal::Rebound) => REBOUND,
        Some(Goal::Outlane) => OUTLANE,
        _ => TO_RIGHT,
    }
}

fn from_right(s: Status) -> Aim {
    if s.guides_shot(Shot::LaunchRamp) {
        return RAMP;
    }
    if s.guides_shot(Shot::Orbit) {
        if matches!(s.goal(), Some(Goal::Bank(TargetBank::Booster))) {
            return aim(TIP, "Green tip", "Flip at the green tip and hold for pink.");
        }
        return ORBIT;
    }
    if s.guides_shot(Shot::RedWormhole) {
        return aim(
            HINGE,
            "Red mark",
            "Flip on red near the hinge for pocket 2.",
        );
    }
    if s.guides_shot(Shot::GreenWormhole) {
        return aim(
            78,
            "Before tip",
            "Flip just before the green tip for pocket 3.",
        );
    }
    if s.guides_shot(Shot::YellowWormhole) {
        return aim(
            TIP,
            "Green tip",
            "Green tip, then hold left to set up pocket 1.",
        );
    }
    match s.goal() {
        Some(Goal::Shot(Shot::BlackHole)) => RIGHT_HOLE,
        Some(Goal::Spin) => RIGHT_FLAG,
        Some(Goal::Bank(TargetBank::Booster)) => pink_targets(s),
        Some(Goal::SpaceWarp) => RIGHT_WARP,
        Some(Goal::Rebound) => REBOUND,
        Some(Goal::Outlane) => OUTLANE,
        _ => TO_LEFT,
    }
}

fn pink_targets(s: Status) -> Aim {
    if !s.target_down(Target {
        bank: TargetBank::Booster,
        spot: Spot::Middle,
    }) {
        aim(46, "Past red", "Flip past red for the middle pink target.")
    } else {
        aim(
            45,
            "Past red",
            "Flip just past red for the low pink target.",
        )
    }
}

const REBOUND: Aim = aim(
    14,
    "At hinge",
    "Flip close to the hinge for a slingshot rebound.",
);
const OUTLANE: Aim = aim(
    39,
    "Near hinge",
    "Aim near the hinge. Check the outlane kickback first.",
);
