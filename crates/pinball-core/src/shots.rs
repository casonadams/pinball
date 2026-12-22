use crate::{Side, Sweep};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    LaunchRamp,
    Hyperspace,
    BlackHole,
    YellowWormhole,
    RedWormhole,
    GreenWormhole,
    GravityWell,
    Orbit,
}

impl Shot {
    pub(crate) const WORMHOLES: [Self; 3] =
        [Self::YellowWormhole, Self::RedWormhole, Self::GreenWormhole];

    pub(crate) fn is_wormhole(self) -> bool {
        Self::WORMHOLES.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::LaunchRamp => "Launch ramp",
            Self::Hyperspace => "Hyperspace",
            Self::BlackHole => "Black hole",
            Self::YellowWormhole => "Yellow wormhole",
            Self::RedWormhole => "Red wormhole",
            Self::GreenWormhole => "Green wormhole",
            Self::GravityWell => "Gravity Well",
            Self::Orbit => "Orbit",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShotPath {
    pub shot: Shot,
    pub mouth: (f32, f32),
    pub radius: f32,
    pub deck: &'static [(f32, f32)],
    pub exit: (f32, f32),
    velocity: (f32, f32),
    hold: f32,
}

mod tracks;
pub(crate) use tracks::{Transit, Travel};

pub(crate) const GRAVITY_WELL_MOUTH: (f32, f32) = (192.0, 359.0);

pub(crate) const RETURN: (f32, f32) = (343.0, 420.0);
pub(crate) const RETURN_VELOCITY: (f32, f32) = (-15.0, 155.0);

/// The outside gates have a bank shot with both flippers down. On the
/// center ramp the incoming angle also affects the passive return.
pub const ORBIT_GATE: (f32, f32) = (99.0, 31.0);
pub const HYPER_GATE: (f32, f32) = (40.0, 239.0);
pub const RAMP_GATE: (f32, f32) = (310.0, 142.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateTarget {
    Multiplier,
    UpperLanes,
    Refuel,
    LeftHazard,
    Mission,
    RightHazard,
    LeftReturn,
}

impl GateTarget {
    pub fn shot(self) -> Shot {
        match self {
            Self::Multiplier | Self::UpperLanes => Shot::Orbit,
            Self::Refuel | Self::LeftHazard => Shot::Hyperspace,
            Self::Mission | Self::RightHazard | Self::LeftReturn => Shot::LaunchRamp,
        }
    }

    fn velocity(self) -> (f32, f32) {
        match self {
            Self::Multiplier => (401.0, 473.0),
            // A shallow kick across the top catches the fuel bank and
            // lets the pop bumpers feed the middle and far lanes.
            Self::UpperLanes => (548.0, 22.0),
            Self::Refuel => (365.0, 326.0),
            // Bank off the outside wall above the green pocket.
            Self::LeftHazard => (-214.0, -591.0),
            // Bank off the medal targets towards the selectors. Dropping
            // them for Science opens a path through the rest of the bank.
            Self::Mission => (-409.0, 5.0),
            Self::RightHazard => (345.0, -409.0),
            // Send the ball below the selectors and into the left inlane.
            Self::LeftReturn => (-364.0, 41.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub position: (f32, f32),
    pub control: Side,
    pub target: GateTarget,
    pub open: bool,
}

impl Shot {
    fn gate(self, raised: [bool; 2], cross_return: bool) -> Option<Gate> {
        let (position, control, target) = match self {
            Self::Orbit if raised == [false; 2] => {
                (ORBIT_GATE, Side::Right, GateTarget::UpperLanes)
            }
            Self::Orbit => (ORBIT_GATE, Side::Left, GateTarget::Multiplier),
            Self::Hyperspace if raised == [false; 2] => {
                (HYPER_GATE, Side::Left, GateTarget::LeftHazard)
            }
            Self::Hyperspace => (HYPER_GATE, Side::Right, GateTarget::Refuel),
            Self::LaunchRamp if cross_return && !raised[0] => {
                (RAMP_GATE, Side::Right, GateTarget::LeftReturn)
            }
            Self::LaunchRamp if raised[1] => (RAMP_GATE, Side::Left, GateTarget::RightHazard),
            Self::LaunchRamp => (RAMP_GATE, Side::Left, GateTarget::Mission),
            _ => return None,
        };
        Some(Gate {
            position,
            control,
            target,
            open: match target {
                GateTarget::UpperLanes | GateTarget::LeftHazard => true,
                GateTarget::LeftReturn => !raised[control.index()],
                _ => raised[control.index()],
            },
        })
    }
}

const LAUNCH_RAMP: ShotPath = ShotPath {
    shot: Shot::LaunchRamp,
    mouth: (crate::CENTER_X, 292.0),
    radius: 15.0,
    deck: &[
        (192., 280.),
        (192., 262.),
        (190., 240.),
        (188., 219.),
        (189., 199.),
        (196., 178.),
        (205., 155.),
        (218., 131.),
        (234., 111.),
        (249., 102.),
        (262., 103.),
        (280., 110.),
        (297., 123.),
        RAMP_GATE,
        (326., 169.),
        (344., 185.),
        (365., 194.),
        (393., 198.),
        (410., 204.),
        (418., 214.),
        (421., 235.),
        (421., 302.),
        (418., 329.),
        (408., 351.),
        (394., 368.),
        (372., 387.),
        (354., 402.),
        RETURN,
    ],
    exit: RETURN,
    velocity: RETURN_VELOCITY,
    hold: 0.0,
};

const HYPERSPACE: ShotPath = ShotPath {
    shot: Shot::Hyperspace,
    mouth: (308., 272.),
    radius: 14.0,
    deck: &[
        (320., 247.),
        (325., 227.),
        (324., 203.),
        (316., 181.),
        (300., 162.),
        (275., 148.),
        (242., 139.),
        (208., 137.),
        (176., 139.),
        (142., 142.),
        (111., 148.),
        (87., 158.),
        (64., 171.),
        (44., 180.),
        (32., 190.),
        (28., 202.),
        (31., 220.),
        HYPER_GATE,
        (44., 258.),
        (45., 275.),
        (42., 293.),
        (38., 314.),
        (36., 339.),
        (36., 380.),
        (41., 420.),
    ],
    exit: (41., 420.),
    velocity: (15.0, 155.0),
    hold: 0.0,
};

const ORBIT: ShotPath = ShotPath {
    shot: Shot::Orbit,
    mouth: (76., 272.),
    radius: 14.0,
    deck: &[
        (57., 250.),
        (32., 231.),
        (16., 212.),
        (7., 188.),
        (5., 166.),
        (5., 96.),
        (8., 75.),
        (16., 58.),
        (30., 44.),
        (50., 34.),
        // Keep a downhill grade through the gate. A ball that barely
        // crosses the crest can otherwise stop on the horizontal run.
        (75., 30.75),
        ORBIT_GATE,
        (124., 32.),
        (145., 33.),
        (160., 35.),
        (176., 40.),
    ],
    exit: (176., 40.),
    velocity: (319., 372.),
    hold: 0.0,
};

pub const SHOT_PATHS: [ShotPath; 8] = [
    LAUNCH_RAMP,
    HYPERSPACE,
    ShotPath {
        shot: Shot::BlackHole,
        mouth: (93.0, 112.0),
        radius: 10.0,
        deck: &[],
        exit: (76.0, 145.0),
        velocity: (215.0, 112.0),
        hold: 0.32,
    },
    ShotPath {
        shot: Shot::YellowWormhole,
        mouth: (80.0, 318.75),
        radius: 11.0,
        deck: &[],
        exit: (92.0, 339.0),
        // Both kickers fire at about 219 units/s. Aim 1 down the left
        // guide and 2 onto the right face. Mirrored feeds let a late
        // flip send the ball back and forth between the two pockets.
        velocity: (77.0, 205.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::RedWormhole,
        mouth: (304.0, 318.75),
        radius: 11.0,
        deck: &[],
        exit: (292.0, 339.0),
        velocity: (-108.0, 190.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GreenWormhole,
        mouth: (54.0, 208.0),
        radius: 11.0,
        deck: &[],
        exit: (66.0, 224.0),
        velocity: (120.0, 138.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GravityWell,
        mouth: GRAVITY_WELL_MOUTH,
        radius: 13.0,
        deck: &[],
        exit: (192.0, 336.0),
        velocity: (160.0, -290.0),
        hold: 0.32,
    },
    ORBIT,
];
