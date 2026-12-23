use pinball_core::{Lane, Shot, Side, Spot, Table, TableEvent as Hit, Target, TargetBank as Bank};

use crate::guidance::{
    Aim, BLUE, HINGE, LEFT_HOLE, LEFT_WARP, RIGHT_FLAG, RIGHT_HOLE, RIGHT_WARP, TIP,
};

#[derive(Clone, Copy)]
pub(super) struct Example {
    pub roll: u32,
    pub name: &'static str,
    pub cue: &'static str,
    end: End,
}

#[derive(Clone, Copy)]
enum End {
    First,
    Flag,
    Switch(Hit),
    Tap(Hit),
    Both(Bank),
}

const fn shot(roll: u32, name: &'static str, cue: &'static str) -> Example {
    Example {
        roll,
        name,
        cue,
        end: End::First,
    }
}

impl Example {
    pub fn aims_at_spinner(&self) -> bool {
        matches!(self.end, End::Switch(Hit::Shot(Shot::LaunchRamp)))
    }

    pub fn aims_at_bumpers(&self) -> bool {
        matches!(self.end, End::Switch(Hit::AttackBumper))
    }

    const fn until(self, end: End) -> Self {
        Self { end, ..self }
    }

    pub fn operate(self, t: &mut Table, tick: u32) {
        match self.end {
            End::Tap(_) if tick == 12 => {
                t.set_flipper(Side::Left, false);
                t.set_flipper(Side::Right, false);
            }
            End::Both(_) if tick == 54 => t.set_flipper(Side::Left, true),
            _ => {}
        }
    }

    pub fn reached(self, event: Hit) -> bool {
        match self.end {
            End::First => matches!(event, Hit::Shot(_) | Hit::AttackBumper | Hit::Target(_)),
            End::Flag => matches!(event, Hit::Spinner(_)),
            End::Switch(goal) | End::Tap(goal) => event == goal,
            End::Both(goal) => matches!(event, Hit::Target(t) if t.bank == goal),
        }
    }
}

const fn warp(aim: Aim) -> Example {
    shot(aim.roll, "Space Warp", aim.hint).until(End::Switch(Hit::SpaceWarp))
}

const fn hole(aim: Aim) -> Example {
    shot(aim.roll, "Black hole", aim.hint)
}

const RAMP: Example = shot(
    BLUE,
    "Launch ramp",
    "Clear the green spinner for a full tank. Any exit works.",
)
.until(End::Switch(Hit::Shot(Shot::LaunchRamp)));

pub(super) const RIGHT: &[Example] = &[
    shot(
        HINGE,
        "Pocket 2",
        "Flip at the red mark near the hinge for a short backhand.",
    ),
    shot(
        36,
        "Boosters",
        "Flip past red to hit the middle pink plate.",
    ),
    shot(
        RIGHT_FLAG.roll,
        "Right flag",
        "Flip past red. The rebound can spin the flag again.",
    )
    .until(End::Flag),
    shot(
        39,
        "Red corner",
        "Shoot past pink. Hold both for a left catch.",
    ),
    shot(
        42,
        "Right launch lane",
        "Shoot the far lane below the cyan bumper.",
    )
    .until(End::Switch(Hit::Lane(Lane::Launch(Spot::Bottom)))),
    shot(
        45,
        "Bumpers",
        "Flip before blue to shoot straight past the ramp.",
    )
    .until(End::Switch(Hit::AttackBumper)),
    shot(
        47,
        "Middle launch lane",
        "Aim just before blue for the middle lane.",
    )
    .until(End::Switch(Hit::Lane(Lane::Launch(Spot::Middle)))),
    shot(
        51,
        "Left launch lane",
        "The lane next to the ramp also scores on the way up.",
    )
    .until(End::Switch(Hit::Lane(Lane::Launch(Spot::Top)))),
    RAMP,
    shot(
        58,
        "Red bank",
        "Press left on the ramp. Hold both for the right red bank.",
    )
    .until(End::Both(Bank::RightHazard)),
    warp(RIGHT_WARP),
    hole(RIGHT_HOLE),
    shot(
        68,
        "Wide lane",
        "Flip just short of the tip to skim past pocket 3.",
    ),
    shot(
        69,
        "Pocket 3",
        "A fraction later, the ball enters the green pocket.",
    ),
    shot(
        TIP,
        "Orbit",
        "Flip at the green tip. Hold right for the bumpers.",
    ),
    shot(
        73,
        "Multiplier",
        "Hold left during Orbit for the blue plates. Catch left.",
    )
    .until(End::Both(Bank::Multiplier)),
    shot(
        74,
        "Far lanes",
        "Tap the green tip. Both down through the gate. Catch right.",
    )
    .until(End::Tap(Hit::Reentry(Spot::Bottom))),
];

pub(super) const LEFT: &[Example] = &[
    shot(
        HINGE,
        "Pocket 1",
        "Flip at the yellow mark near the hinge for a short backhand.",
    ),
    shot(
        35,
        "Pocket 3",
        "Just past yellow, the ball climbs the left side into pocket 3.",
    ),
    shot(
        38,
        "Mission bank",
        "Shoot past the flag to hit the low orange target.",
    ),
    shot(
        40,
        "Left flag",
        "Flip past yellow. A faster pass earns more spins.",
    )
    .until(End::Flag),
    hole(LEFT_HOLE),
    shot(
        44,
        "Destination",
        "These plates set the exit for a numbered pocket.",
    ),
    warp(LEFT_WARP),
    shot(50, "Medals", "Flip before blue to reach the gold plates."),
    shot(
        53,
        "Short ramp",
        "Just shy of blue. The ball rolls back. Hold right to catch.",
    ),
    RAMP,
    shot(
        60,
        "Bumpers",
        "Flip just past blue to reach the bumpers across the table.",
    )
    .until(End::Switch(Hit::AttackBumper)),
    shot(
        65,
        "Red corner",
        "Shoot between cyan and pink. Hold both to catch right.",
    ),
    shot(
        68,
        "Boosters",
        "Flip a little later for the middle pink plate.",
    ),
    shot(
        TIP,
        "Hyperspace",
        "Hold left to return left. Hold right for the bonus lane.",
    ),
    shot(
        74,
        "Left hazards",
        "Tap the purple tip. Both down through the gate. Catch left.",
    )
    .until(End::Tap(Hit::Target(Target {
        bank: Bank::LeftHazard,
        spot: Spot::Bottom,
    }))),
];
