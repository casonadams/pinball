//! One recommendation for the shot from a catch. The HUD and the marks on
//! the table share it. The timing only ever drives a copy of the live ball.
use pinball_core::{
    BallStatus, GateTarget, MissionGoal as Goal, MissionStatus, Rank, Shot, Side, Spot, Status,
    Target, TargetBank,
};

pub const HINGE: u32 = 30;
pub const BLUE: u32 = 56;
pub const TIP: u32 = 72;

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
    "Release, then flip at the green tip for Orbit.",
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
const REFUEL_LEFT: Aim = aim(TIP, "Purple tip", "Refuel · Purple tip, then hold right.");

// A third of a tank leaves time to catch, aim and retry a missed shot.
pub fn needs_fuel(s: Status) -> bool {
    matches!(s.ball, BallStatus::Live(_)) && !s.tilt_active() && s.fuel_seconds <= 11
}

pub fn from_catch(side: Side, s: Status) -> Aim {
    if s.gravity_well {
        return aim(BLUE, "Blue mark", "Flip on blue for the well. Catch right.");
    }
    if needs_fuel(s) {
        return match side {
            Side::Right => aim(BLUE, "Blue mark", "Refuel · Flip on blue, then hold both."),
            Side::Left => REFUEL_LEFT,
        };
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
    matches!(
        s.goal(),
        Some(Goal::Spin | Goal::Refuel | Goal::Shot(Shot::Hyperspace))
    ) && [Spot::Top, Spot::Middle, Spot::Bottom]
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
        (Side::Right, GateTarget::RightHazard) => {
            let hint = match goal {
                Some(Goal::Rebound) => "Flip on blue, then hold both to refuel.",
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
        (Side::Right, GateTarget::Multiplier | GateTarget::Refuel) => TO_LEFT,
        (Side::Right, GateTarget::LeftReturn) => aim(
            BLUE,
            "Blue mark",
            "Flip on blue. Tap to switch sides or hold right.",
        ),
        (Side::Left, GateTarget::LeftReturn) => RAMP,
        (Side::Left, GateTarget::Refuel) => REFUEL_LEFT,
        (Side::Left, _) => TO_RIGHT,
    }
}

fn from_left(s: Status) -> Aim {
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
        return aim(35, "Past yellow", "Flip just past yellow for pocket 3.");
    }
    if s.guides_shot(Shot::RedWormhole) {
        return aim(
            TIP,
            "Purple tip",
            "Purple tip, then hold right to set up pocket 2.",
        );
    }
    match s.goal() {
        Some(Goal::Shot(Shot::Hyperspace) | Goal::Spin) => HYPER,
        Some(Goal::Rebound) => REBOUND,
        Some(Goal::Outlane) => OUTLANE,
        _ => TO_RIGHT,
    }
}

fn from_right(s: Status) -> Aim {
    if s.goal() == Some(Goal::ReentryBank) {
        return match s.next_lane() {
            Some(Spot::Middle) => aim(
                49,
                "Before blue",
                "Flip before blue for the middle top lane.",
            ),
            Some(Spot::Bottom) if s.nudges < 2 => aim(
                TIP,
                "Green tip",
                "Green tip. Nudge left below the middle top lane.",
            ),
            _ => ORBIT,
        };
    }
    if s.guides_shot(Shot::LaunchRamp) {
        return RAMP;
    }
    if s.guides_shot(Shot::Orbit) {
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
            69,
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
        Some(Goal::Shot(Shot::BlackHole)) => {
            aim(76, "Very tip", "Flip at the very end for the black hole.")
        }
        Some(Goal::Bank(TargetBank::LeftHazard)) => aim(
            63,
            "Past blue",
            "Flip past blue to bank into the left targets.",
        ),
        Some(Goal::Bank(TargetBank::Booster)) => pink_targets(s),
        Some(Goal::LaunchBank) if s.next_lane() == Some(Spot::Middle) => aim(
            45,
            "Before blue",
            "Flip before blue for the middle launch lane.",
        ),
        Some(Goal::LaunchBank) => aim(
            42,
            "Past red",
            "Flip past red for the far right launch lane.",
        ),
        Some(Goal::SpaceWarp) => aim(
            68,
            "Before tip",
            "Flip just before the tip for the Space Warp bank shot.",
        ),
        Some(Goal::Rebound) => REBOUND,
        Some(Goal::Outlane) => OUTLANE,
        _ => TO_LEFT,
    }
}

fn pink_targets(s: Status) -> Aim {
    let open = |spot| {
        s.target_down(Target {
            bank: TargetBank::Booster,
            spot,
        })
    };
    if !open(Spot::Middle) {
        aim(37, "Past red", "Flip past red for the middle pink target.")
    } else if !open(Spot::Bottom) {
        aim(
            35,
            "Past red",
            "Flip just past red for the low pink target.",
        )
    } else {
        aim(
            39,
            "Past red",
            "Flip between red and blue for the top pink target.",
        )
    }
}

const REBOUND: Aim = aim(
    18,
    "At hinge",
    "Flip close to the hinge for a slingshot rebound.",
);
const OUTLANE: Aim = aim(
    28,
    "Near hinge",
    "Aim near the hinge. Check the outlane kickback first.",
);
