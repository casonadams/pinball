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

impl ShotPath {
    fn accepts(&self, (x, y): (f32, f32), (dx, dy): (f32, f32)) -> bool {
        let offset = (x - self.mouth.0, y - self.mouth.1);
        if offset.0.powi(2) + offset.1.powi(2) > self.radius.powi(2) {
            return false;
        }
        if self.deck.is_empty() {
            return true;
        }
        // A scoop takes a slow roll. To climb a track the ball must still
        // be approaching the lip from below with enough forward speed.
        // Orbit and Hyperspace take cross-table shots. The ramp faces down.
        let slope = if self.shot == Shot::LaunchRamp {
            0.35
        } else {
            1.0
        };
        dy < -350.0
            && offset.1 >= 0.0
            && offset.0 * dx + offset.1 * dy < 0.0
            && dx.abs() <= -dy * slope
    }
}

pub(crate) const GRAVITY_WELL_MOUTH: (f32, f32) = (154.0, 340.0);

pub(crate) const RETURN: (f32, f32) = (237.0, 345.0);
pub(crate) const RETURN_VELOCITY: (f32, f32) = (-50.0, 155.0);

/// Flipper-operated gates. A raised left arm opens the ramp exit and the
/// right arm sets the direction of its diverter at the instant of release.
pub const ORBIT_GATE: (f32, f32) = (57.0, 34.0);
pub const HYPER_GATE: (f32, f32) = (56.0, 236.0);
pub const RAMP_GATE: (f32, f32) = (254.0, 151.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateTarget {
    Multiplier,
    Refuel,
    Mission,
    RightHazard,
}

impl GateTarget {
    pub fn shot(self) -> Shot {
        match self {
            Self::Multiplier => Shot::Orbit,
            Self::Refuel => Shot::Hyperspace,
            Self::Mission | Self::RightHazard => Shot::LaunchRamp,
        }
    }

    fn velocity(self) -> (f32, f32) {
        match self {
            Self::Multiplier => (140.0, 155.0),
            Self::Refuel => (-25.0, 160.0),
            // Bank off the bumper toward the selectors. Once the front
            // drops are down, this angle also reaches the back row.
            Self::Mission => (-262.0, 412.0),
            Self::RightHazard => (375.0, -165.0),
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
    fn gate(self, raised: [bool; 2]) -> Option<Gate> {
        let (position, control, target) = match self {
            Self::Orbit => (ORBIT_GATE, Side::Left, GateTarget::Multiplier),
            Self::Hyperspace => (HYPER_GATE, Side::Right, GateTarget::Refuel),
            Self::LaunchRamp if raised[1] => (RAMP_GATE, Side::Left, GateTarget::RightHazard),
            Self::LaunchRamp => (RAMP_GATE, Side::Left, GateTarget::Mission),
            _ => return None,
        };
        Some(Gate {
            position,
            control,
            target,
            open: raised[control.index()],
        })
    }
}

const LAUNCH_RAMP: ShotPath = ShotPath {
    shot: Shot::LaunchRamp,
    mouth: (crate::CENTER_X, 291.0),
    radius: 15.25,
    deck: &[
        (147.0, 265.0),
        (141.0, 242.0),
        (139.0, 223.0),
        (140.0, 205.0),
        (149.0, 172.0),
        (158.0, 149.0),
        (171.0, 129.0),
        (181.0, 118.0),
        (192.0, 111.0),
        (204.0, 110.0),
        (217.0, 114.0),
        (231.0, 123.0),
        (244.0, 135.0),
        RAMP_GATE,
        (265.0, 156.0),
        (286.0, 157.0),
        (297.0, 162.0),
        (305.0, 171.0),
        (310.0, 187.0),
        (310.0, 233.0),
        (308.0, 251.0),
        (302.0, 265.0),
        (290.0, 281.0),
        (262.0, 309.0),
        RETURN,
    ],
    exit: RETURN,
    velocity: RETURN_VELOCITY,
    hold: 0.0,
};

const HYPERSPACE: ShotPath = ShotPath {
    shot: Shot::Hyperspace,
    mouth: (205.0, 312.0),
    radius: 9.0,
    deck: &[
        (202.0, 258.0),
        (199.0, 233.0),
        (193.0, 210.0),
        (181.0, 189.0),
        (165.0, 174.0),
        (146.0, 163.0),
        (128.0, 158.0),
        (110.0, 158.0),
        (91.0, 163.0),
        (76.0, 171.0),
        (66.0, 183.0),
        (58.0, 200.0),
        (55.0, 219.0),
        HYPER_GATE,
        (62.0, 255.0),
        (63.0, 267.0),
        (60.0, 282.0),
        (50.0, 303.0),
        (39.0, 343.0),
    ],
    exit: (39.0, 343.0),
    velocity: (52.0, 155.0),
    hold: 0.0,
};

// The outer track empties above the first re-entry rollover. The ball
// must actually cross it, so a nudge can still change the outcome.
const ORBIT: ShotPath = ShotPath {
    shot: Shot::Orbit,
    mouth: (24.0, 220.0),
    radius: 12.0,
    deck: &[
        (2.0, 191.0),
        (-7.0, 171.0),
        (-9.0, 148.0),
        (-9.0, 97.0),
        (-6.0, 77.0),
        (1.0, 62.0),
        (14.0, 48.0),
        (32.0, 39.0),
        ORBIT_GATE,
        (79.0, 32.0),
        (104.0, 33.0),
        (119.0, 35.0),
        (134.0, 40.0),
    ],
    exit: (134.0, 40.0),
    velocity: (80.0, 256.0),
    hold: 0.0,
};

pub const SHOT_PATHS: [ShotPath; 8] = [
    LAUNCH_RAMP,
    HYPERSPACE,
    ShotPath {
        shot: Shot::BlackHole,
        mouth: (59.0, 151.0),
        radius: 12.0,
        deck: &[],
        exit: (66.0, 173.0),
        velocity: (215.0, 112.0),
        hold: 0.32,
    },
    ShotPath {
        shot: Shot::YellowWormhole,
        mouth: (99.0, 294.0),
        radius: 11.0,
        deck: &[],
        exit: (217.0, 277.0),
        velocity: (-108.0, 190.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::RedWormhole,
        mouth: (239.0, 256.0),
        radius: 11.0,
        deck: &[],
        exit: (128.0, 314.0),
        velocity: (112.0, 160.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GreenWormhole,
        mouth: (33.0, 278.0),
        radius: 11.0,
        deck: &[],
        exit: (88.0, 307.0),
        velocity: (120.0, 138.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GravityWell,
        mouth: GRAVITY_WELL_MOUTH,
        radius: 13.0,
        deck: &[],
        exit: (155.0, 315.0),
        velocity: (150.0, -480.0),
        hold: 0.32,
    },
    ORBIT,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transit {
    index: usize,
    exit_index: usize,
    waypoint: usize,
    wait: f32,
    ramp_armed: bool,
}

impl Transit {
    pub(crate) fn enter(
        position: (f32, f32),
        velocity: (f32, f32),
        gravity_well: bool,
    ) -> Option<Self> {
        SHOT_PATHS
            .iter()
            .position(|path| {
                (path.shot != Shot::GravityWell || gravity_well) && path.accepts(position, velocity)
            })
            .map(|index| Self {
                index,
                exit_index: index,
                waypoint: 0,
                wait: SHOT_PATHS[index].hold,
                ramp_armed: false,
            })
    }

    pub(crate) fn path(self) -> &'static ShotPath {
        &SHOT_PATHS[self.index]
    }

    pub(crate) fn redirect_to(&mut self, destination: Shot) {
        self.exit_index = SHOT_PATHS
            .iter()
            .position(|path| path.shot == destination)
            .expect("wormhole destination must have a shot path");
    }

    fn gate(self, raised: [bool; 2]) -> Option<Gate> {
        let shot = self.path().shot;
        if shot == Shot::LaunchRamp && !self.ramp_armed {
            return None;
        }
        shot.gate(raised)
    }

    pub(super) fn upcoming_gate(self, raised: [bool; 2]) -> Option<Gate> {
        let path = self.path();
        let gate = self.gate(raised)?;
        path.deck[self.waypoint.saturating_sub(1)..]
            .contains(&gate.position)
            .then_some(gate)
    }

    pub(super) fn step(&mut self, position: &mut (f32, f32), sweep: Sweep) -> Option<(f32, f32)> {
        let path = self.path();
        // A flipper held through the shot must not reroute its own return.
        // Hold left during the ride to open the ramp's side exit.
        let raised = sweep.raised();
        self.ramp_armed |= !raised[Side::Left.index()];
        // A waypoint is snapped exactly when reached. Dropping off the
        // rail here sends the ball through actual target contacts below.
        if let Some(gate) = self.gate(raised)
            && *position == gate.position
            && gate.open
        {
            return Some(gate.target.velocity());
        }
        // Move through the mouth at track speed. Snapping to its center
        // on the contact tick can skip a whole ball diameter.
        let target = if self.waypoint == 0 {
            Some(path.mouth)
        } else {
            path.deck.get(self.waypoint - 1).copied()
        };
        if let Some((x, y)) = target {
            let (dx, dy) = (x - position.0, y - position.1);
            let distance = crate::distance(dx, dy);
            let speed = if path.deck.is_empty() { 480.0 } else { 520.0 };
            let travel = speed * crate::STEP;
            if distance <= travel {
                *position = (x, y);
                self.waypoint += 1;
            } else {
                position.0 += dx * (travel / distance);
                position.1 += dy * (travel / distance);
            }
        } else if self.wait > 0.0 {
            self.wait -= crate::STEP;
        } else {
            let exit = &SHOT_PATHS[self.exit_index];
            *position = exit.exit;
            return Some(exit.velocity);
        }
        None
    }
}
