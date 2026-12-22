use crate::{FLIPPER_PIVOTS, FLIPPER_RADIUS, TableEvent};

#[derive(Clone, Copy, Debug)]
pub enum FixtureKind {
    Bumper,
    Satellite,
    LaunchBumper,
    Slingshot,
    Target(Target),
    Guide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Top,
    Middle,
    Bottom,
}

impl Spot {
    pub(crate) const fn bit(self) -> u16 {
        1 << self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetBank {
    Mission,
    Fuel,
    Booster,
    Medal,
    Multiplier,
    LeftHazard,
    RightHazard,
    Destination,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub bank: TargetBank,
    pub spot: Spot,
}

impl Target {
    pub(crate) fn is_down(self, dropped: u16) -> bool {
        self.science_mask() & dropped != 0
    }

    pub(crate) fn science_mask(self) -> u16 {
        match self.bank {
            TargetBank::Booster => self.spot.bit(),
            TargetBank::Medal => self.spot.bit() << 3,
            TargetBank::Multiplier => self.spot.bit() << 6,
            TargetBank::Mission
            | TargetBank::Fuel
            | TargetBank::LeftHazard
            | TargetBank::RightHazard
            | TargetBank::Destination => 0,
        }
    }

    pub(crate) fn points(self) -> u64 {
        match self.bank {
            TargetBank::Mission => 1_000,
            TargetBank::Fuel
            | TargetBank::LeftHazard
            | TargetBank::RightHazard
            | TargetBank::Destination => 750,
            TargetBank::Medal => 1_500,
            TargetBank::Booster | TargetBank::Multiplier => 500,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Fixture {
    pub kind: FixtureKind,
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub radius: f32,
}

pub const SLING_BACKS: [(f32, f32); 2] = [(51.0, 369.0), (224.0, 369.0)];

const DIVIDERS: [(f32, f32); 2] = [(27., 379.), (248., 379.)];

const fn inlane(side: usize) -> Fixture {
    let ends = [DIVIDERS[side], FLIPPER_PIVOTS[side]];
    segment(FixtureKind::Guide, ends, FLIPPER_RADIUS)
}

pub const FIXTURES: &[Fixture] = &[
    bumper((233.0, 90.0)),
    bumper((172.0, 62.0)),
    bumper((192.0, 111.0)),
    segment(FixtureKind::Satellite, [(116.0, 103.0); 2], 13.0),
    segment(FixtureKind::LaunchBumper, [(230.0, 222.0); 2], 10.0),
    target(
        TargetBank::LeftHazard,
        Spot::Top,
        [(27.0, 76.0), (31.0, 83.0)],
    ),
    target(
        TargetBank::LeftHazard,
        Spot::Middle,
        [(32.0, 96.0), (36.0, 103.0)],
    ),
    target(
        TargetBank::LeftHazard,
        Spot::Bottom,
        [(37.0, 116.0), (41.0, 123.0)],
    ),
    target(
        TargetBank::RightHazard,
        Spot::Top,
        [(270.0, 67.0), (275.0, 74.0)],
    ),
    target(
        TargetBank::RightHazard,
        Spot::Middle,
        [(271.0, 88.0), (276.0, 95.0)],
    ),
    target(
        TargetBank::RightHazard,
        Spot::Bottom,
        [(272.0, 109.0), (277.0, 116.0)],
    ),
    segment(FixtureKind::Slingshot, [(55.0, 325.0), (80.0, 370.0)], 6.0),
    segment(
        FixtureKind::Slingshot,
        [(220.0, 325.0), (201.0, 370.0)],
        6.0,
    ),
    target(
        TargetBank::Mission,
        Spot::Top,
        [(79.0, 196.0), (87.0, 208.0)],
    ),
    target(
        TargetBank::Mission,
        Spot::Middle,
        [(88.0, 217.0), (96.0, 229.0)],
    ),
    target(
        TargetBank::Mission,
        Spot::Bottom,
        [(93.0, 239.0), (97.0, 251.0)],
    ),
    target(TargetBank::Fuel, Spot::Top, [(140.0, 25.0), (152.0, 25.0)]),
    target(
        TargetBank::Fuel,
        Spot::Middle,
        [(176.0, 25.0), (188.0, 25.0)],
    ),
    target(
        TargetBank::Fuel,
        Spot::Bottom,
        [(212.0, 25.0), (224.0, 25.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Top,
        [(218.0, 247.0), (221.0, 255.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Middle,
        [(222.0, 267.0), (225.0, 275.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Bottom,
        [(226.0, 287.0), (229.0, 295.0)],
    ),
    target(
        TargetBank::Medal,
        Spot::Top,
        [(114.0, 193.0), (124.0, 189.0)],
    ),
    target(
        TargetBank::Medal,
        Spot::Middle,
        [(133.0, 184.0), (143.0, 180.0)],
    ),
    target(
        TargetBank::Medal,
        Spot::Bottom,
        [(152.0, 175.0), (162.0, 171.0)],
    ),
    target(
        TargetBank::Multiplier,
        Spot::Top,
        [(59.0, 89.0), (67.0, 86.0)],
    ),
    target(
        TargetBank::Multiplier,
        Spot::Middle,
        [(75.0, 83.0), (83.0, 80.0)],
    ),
    target(
        TargetBank::Multiplier,
        Spot::Bottom,
        [(91.0, 77.0), (99.0, 74.0)],
    ),
    target(
        TargetBank::Destination,
        Spot::Top,
        [(118.0, 244.0), (124.0, 249.0)],
    ),
    target(
        TargetBank::Destination,
        Spot::Middle,
        [(125.0, 258.0), (131.0, 263.0)],
    ),
    target(
        TargetBank::Destination,
        Spot::Bottom,
        [(132.0, 272.0), (138.0, 277.0)],
    ),
    // The back of each sling and the divider form a rolling feed.
    segment(FixtureKind::Guide, [(55.0, 325.0), SLING_BACKS[0]], 2.0),
    segment(FixtureKind::Guide, [SLING_BACKS[0], (80.0, 370.0)], 2.0),
    segment(FixtureKind::Guide, [(220.0, 325.0), SLING_BACKS[1]], 2.0),
    segment(FixtureKind::Guide, [SLING_BACKS[1], (201.0, 370.0)], 2.0),
    segment(FixtureKind::Guide, [(23.0, 323.0), DIVIDERS[0]], 4.0),
    segment(FixtureKind::Guide, [(252.0, 323.0), DIVIDERS[1]], 4.0),
    inlane(0),
    inlane(1),
];

const fn target(bank: TargetBank, spot: Spot, ends: [(f32, f32); 2]) -> Fixture {
    segment(FixtureKind::Target(Target { bank, spot }), ends, 4.0)
}

const fn bumper(center: (f32, f32)) -> Fixture {
    segment(FixtureKind::Bumper, [center, center], 13.0)
}

const fn segment(kind: FixtureKind, [start, end]: [(f32, f32); 2], radius: f32) -> Fixture {
    Fixture {
        kind,
        start,
        end,
        radius,
    }
}

impl FixtureKind {
    /// A fresh impact and the corresponding guidance lamp use the same event.
    pub fn event(self) -> Option<TableEvent> {
        match self {
            Self::Bumper => Some(TableEvent::AttackBumper),
            Self::Satellite => Some(TableEvent::SatelliteBumper),
            Self::LaunchBumper => Some(TableEvent::LaunchBumper),
            Self::Slingshot => Some(TableEvent::Slingshot),
            Self::Target(target) => Some(TableEvent::Target(target)),
            Self::Guide => None,
        }
    }

    pub(crate) fn kick(self) -> f32 {
        match self {
            Self::Bumper | Self::Satellite | Self::LaunchBumper => 230.0,
            Self::Slingshot => 145.0,
            Self::Target(_) | Self::Guide => 0.0,
        }
    }
}
