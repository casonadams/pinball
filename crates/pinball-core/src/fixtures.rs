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
    segment(FixtureKind::Slingshot, [(34.0, 325.0), (65.0, 370.0)], 6.0),
    segment(
        FixtureKind::Slingshot,
        [(256.0, 325.0), (231.0, 370.0)],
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
        [(97.0, 238.0), (105.0, 250.0)],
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
        [(250.0, 265.0), (253.0, 273.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Middle,
        [(254.0, 285.0), (257.0, 293.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Bottom,
        [(258.0, 305.0), (261.0, 313.0)],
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
        [(53.0, 97.0), (61.0, 94.0)],
    ),
    target(
        TargetBank::Multiplier,
        Spot::Middle,
        [(70.0, 90.0), (78.0, 87.0)],
    ),
    target(
        TargetBank::Multiplier,
        Spot::Bottom,
        [(87.0, 83.0), (95.0, 80.0)],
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
    segment(
        FixtureKind::Guide,
        [(9.0, 383.0), FLIPPER_PIVOTS[0]],
        FLIPPER_RADIUS,
    ),
    segment(
        FixtureKind::Guide,
        [(257.0, 391.0), FLIPPER_PIVOTS[1]],
        FLIPPER_RADIUS,
    ),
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
