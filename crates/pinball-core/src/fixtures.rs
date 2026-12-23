use crate::{FLIPPER_PIVOTS, FLIPPER_RADIUS, TableEvent};

#[derive(Clone, Copy, Debug)]
pub enum FixtureKind {
    Bumper,
    Satellite,
    LaunchBumper,
    Slingshot,
    Target(Target),
    Guide,
    Inlane,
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

pub const SLING_BACKS: [(f32, f32); 2] = [(53., 455.), (331., 455.)];
const SLINGS: [[(f32, f32); 2]; 2] = [[(58., 390.), (102., 485.)], [(326., 390.), (282., 485.)]];

/// Divider, turn and pivot. Use the same incline and rubber height as
/// the resting flipper for a continuous rolling surface across the joint.
pub const INLANES: [[(f32, f32); 3]; 2] = [feed(0, 1.), feed(1, -1.)];

const fn feed(side: usize, direction: f32) -> [(f32, f32); 3] {
    let (x, y) = FLIPPER_PIVOTS[side];
    [
        (x - direction * 94., 473.),
        (x - direction * 74., y - 74. * crate::flippers::SLOPE),
        (x, y),
    ]
}

const fn inlane(side: usize, start: usize) -> Fixture {
    let path = INLANES[side];
    segment(
        FixtureKind::Inlane,
        [path[start], path[start + 1]],
        FLIPPER_RADIUS,
    )
}

pub const FIXTURES: &[Fixture] = &[
    bumper((275.0, 90.0)),
    bumper((214.0, 62.0)),
    bumper((234.0, 111.0)),
    segment(FixtureKind::Satellite, [(158.0, 103.0); 2], 13.0),
    segment(FixtureKind::LaunchBumper, [(280.0, 169.0); 2], 11.0),
    segment(FixtureKind::Slingshot, SLINGS[0], 6.0),
    segment(FixtureKind::Slingshot, SLINGS[1], 6.0),
    target(
        TargetBank::LeftHazard,
        Spot::Top,
        [(32.0, 75.0), (37.0, 84.0)],
    ),
    target(
        TargetBank::LeftHazard,
        Spot::Middle,
        [(35.0, 97.0), (40.0, 106.0)],
    ),
    target(
        TargetBank::LeftHazard,
        Spot::Bottom,
        [(38.0, 119.0), (43.0, 128.0)],
    ),
    target(
        TargetBank::RightHazard,
        Spot::Top,
        [(346.0, 68.0), (351.0, 77.0)],
    ),
    target(
        TargetBank::RightHazard,
        Spot::Middle,
        [(352.0, 88.0), (357.0, 97.0)],
    ),
    // The lower end reaches the apex of an earlier right backhand.
    // Keep the high end clear of the traveling ramp bank shot.
    target(
        TargetBank::RightHazard,
        Spot::Bottom,
        [(351.0, 111.0), (346.0, 129.25)],
    ),
    target(
        TargetBank::Mission,
        Spot::Top,
        [(74.0, 174.0), (82.0, 186.0)],
    ),
    target(
        TargetBank::Mission,
        Spot::Middle,
        [(82.0, 198.0), (90.0, 210.0)],
    ),
    target(
        TargetBank::Mission,
        Spot::Bottom,
        [(90.0, 222.0), (98.0, 234.0)],
    ),
    target(TargetBank::Fuel, Spot::Top, [(182.0, 25.0), (194.0, 25.0)]),
    target(
        TargetBank::Fuel,
        Spot::Middle,
        [(218.0, 25.0), (230.0, 25.0)],
    ),
    target(
        TargetBank::Fuel,
        Spot::Bottom,
        [(254.0, 25.0), (266.0, 25.0)],
    ),
    // Leave a shooting lane between the cyan bumper and the pink bank.
    // A progressively later cross-table flip can pick off each red plate.
    target(
        TargetBank::Booster,
        Spot::Top,
        [(342.0, 172.0), (336.0, 162.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Middle,
        [(342.0, 196.0), (336.0, 186.0)],
    ),
    target(
        TargetBank::Booster,
        Spot::Bottom,
        [(342.0, 220.0), (336.0, 210.0)],
    ),
    // Keep the seams narrower than a ball can settle into. On the
    // uphill side of each bank a slow ball can now roll over the joint
    // without balancing on two rounded ends.
    target(
        TargetBank::Medal,
        Spot::Top,
        [(159.0, 185.0), (169.0, 181.0)],
    ),
    target(
        TargetBank::Medal,
        Spot::Middle,
        [(175.0, 178.0), (190.0, 172.0)],
    ),
    target(
        TargetBank::Medal,
        Spot::Bottom,
        [(196.0, 169.0), (211.0, 163.0)],
    ),
    multiplier(Spot::Top, (101.0, 89.0), 9.75),
    multiplier(Spot::Middle, (117.0, 83.0), 9.75),
    multiplier(Spot::Bottom, (133.0, 77.0), 8.0),
    target(
        TargetBank::Destination,
        Spot::Top,
        [(119.0, 158.0), (126.0, 164.0)],
    ),
    target(
        TargetBank::Destination,
        Spot::Middle,
        [(127.0, 177.0), (134.0, 183.0)],
    ),
    target(
        TargetBank::Destination,
        Spot::Bottom,
        [(135.0, 196.0), (142.0, 202.0)],
    ),
    // The back of each sling and the divider form a rolling feed.
    segment(FixtureKind::Guide, [SLINGS[0][0], SLING_BACKS[0]], 2.0),
    segment(FixtureKind::Guide, [SLING_BACKS[0], SLINGS[0][1]], 2.0),
    segment(FixtureKind::Guide, [SLINGS[1][0], SLING_BACKS[1]], 2.0),
    segment(FixtureKind::Guide, [SLING_BACKS[1], SLINGS[1][1]], 2.0),
    // One continuous divider per side keeps the outlane separate all
    // the way past the kickback switch and ends at the apron.
    segment(FixtureKind::Guide, [(23., 388.), (22., 522.)], 4.),
    segment(FixtureKind::Guide, [(361., 388.), (362., 522.)], 4.),
    inlane(0, 0),
    inlane(1, 0),
    inlane(0, 1),
    inlane(1, 1),
    // The underside of each deflector turns a lit kickback across the bed.
    // The upper edge sheds descending balls towards the inlane.
    segment(FixtureKind::Guide, [(0., 312.), (17., 296.)], 3.),
    segment(FixtureKind::Guide, [(384., 312.), (367., 296.)], 3.),
    segment(FixtureKind::Guide, [(0., 271.), (17., 296.)], 3.),
    segment(FixtureKind::Guide, [(384., 271.), (367., 296.)], 3.),
];

const fn target(bank: TargetBank, spot: Spot, ends: [(f32, f32); 2]) -> Fixture {
    segment(FixtureKind::Target(Target { bank, spot }), ends, 4.0)
}

const fn multiplier(spot: Spot, (x, y): (f32, f32), span: f32) -> Fixture {
    // All three faces lie on the same incline, rising three units in eight.
    let end = (x + span, y - span * 3. / 8.);
    target(TargetBank::Multiplier, spot, [(x, y), end])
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
            Self::Guide | Self::Inlane => None,
        }
    }

    pub(crate) fn kick(self, along: f32) -> f32 {
        match self {
            Self::Bumper | Self::Satellite | Self::LaunchBumper => 230.0,
            // The kicker is near the top of the rubber. A hit nearer
            // the lower post loses leverage and breaks cross-field loops.
            Self::Slingshot => 155.0 * (1.0 - 0.55 * along * along),
            Self::Target(_) | Self::Guide | Self::Inlane => 0.0,
        }
    }
}
