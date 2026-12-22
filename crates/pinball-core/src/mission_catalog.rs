use crate::{Shot, Side, TargetBank};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mission {
    TargetPractice,
    ReentryTraining,
    LaunchTraining,
    Science,
    AlienMenace,
    Rescue,
    BugHunt,
    Secret,
    BlackHoleThreat,
    SpaceRadiation,
    StrayComet,
    CosmicPlague,
    DoomsdayMachine,
    Recon,
    SatelliteRetrieval,
    TimeWarp,
    Maelstrom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rank {
    #[default]
    Cadet,
    Ensign,
    Lieutenant,
    Captain,
    LieutenantCommander,
    Commander,
    Commodore,
    Admiral,
    FleetAdmiral,
}

impl Rank {
    const ALL: [Self; 9] = [
        Self::Cadet,
        Self::Ensign,
        Self::Lieutenant,
        Self::Captain,
        Self::LieutenantCommander,
        Self::Commander,
        Self::Commodore,
        Self::Admiral,
        Self::FleetAdmiral,
    ];

    pub fn name(self) -> &'static str {
        [
            "Cadet",
            "Ensign",
            "Lieutenant",
            "Captain",
            "Lt. Commander",
            "Commander",
            "Commodore",
            "Admiral",
            "Fleet Admiral",
        ][self as usize]
    }

    pub fn required(self) -> u8 {
        match self {
            Self::Cadet | Self::Ensign | Self::Lieutenant => 18,
            Self::Captain | Self::LieutenantCommander => 19,
            _ => 18,
        }
    }

    pub(crate) fn shift(self, step: i8) -> Self {
        Self::ALL[(self as i8 + step).clamp(0, 8) as usize]
    }

    /// Expected final orange target of an unnudged, full-charge opening.
    pub fn opening(self, aim: Option<Side>) -> Mission {
        let [top, middle, bottom, _] = self.board();
        match aim {
            Some(Side::Left) => bottom,
            Some(Side::Right) => top,
            None => middle,
        }
    }

    pub(crate) fn board(self) -> [Mission; 4] {
        use Mission::*;
        match self {
            Self::Cadet => [LaunchTraining, ReentryTraining, TargetPractice, Science],
            Self::Ensign | Self::Lieutenant => [BugHunt, Rescue, AlienMenace, Secret],
            Self::Captain | Self::LieutenantCommander => {
                [StrayComet, SpaceRadiation, BlackHoleThreat, CosmicPlague]
            }
            Self::Commander | Self::Commodore => {
                [SatelliteRetrieval, Recon, DoomsdayMachine, TimeWarp]
            }
            Self::Admiral | Self::FleetAdmiral => [CosmicPlague, Secret, TimeWarp, Maelstrom],
        }
    }

    pub(crate) fn acceptance_points(self) -> u64 {
        match self {
            Self::Cadet => 10_000,
            Self::Admiral | Self::FleetAdmiral => 30_000,
            _ => 20_000,
        }
    }
}

/// The contact a mission stage counts, independent of the route into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Bump,
    Reentry,
    ReentryBank,
    Shot(Shot),
    Drop,
    Target,
    Spot,
    Bank(TargetBank),
    LaunchBank,
    Wormhole,
    Spin,
    SpaceWarp,
    Outlane,
    AnyLane,
    Satellite,
    Rebound,
    Warp,
    Refuel,
}

impl Goal {
    fn label(self) -> &'static str {
        match self {
            Self::Bump => "bumper hits",
            Self::Reentry => "upper lanes",
            Self::ReentryBank => "different re-entry lanes",
            Self::Shot(Shot::LaunchRamp) => "ramp shots",
            Self::Shot(shot) => shot.name(),
            Self::Drop => "drop targets",
            Self::Target => "targets",
            Self::Spot => "spot targets",
            Self::Bank(TargetBank::Booster) => "booster targets",
            Self::Bank(TargetBank::LeftHazard) => "left hazard targets",
            Self::Bank(TargetBank::RightHazard) => "right hazard targets",
            Self::Bank(_) => "bank targets",
            Self::LaunchBank => "different launch lanes",
            Self::Wormhole => "wormhole shots",
            Self::Spin => "flag spins",
            Self::SpaceWarp => "space warp rollovers",
            Self::Outlane => "outlane crossings",
            Self::AnyLane => "lane crossings",
            Self::Satellite => "lone bumper hits",
            Self::Rebound => "rebound hits",
            Self::Warp => "Ramp forward or Hyperspace back",
            Self::Refuel => "ramp refills",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Step(pub(crate) Goal, pub(crate) u8);

impl Mission {
    pub fn name(self) -> &'static str {
        use Mission::*;
        match self {
            TargetPractice => "Target Practice",
            ReentryTraining => "Re-entry Training",
            LaunchTraining => "Launch Training",
            Science => "Science",
            AlienMenace => "Alien Menace",
            Rescue => "Rescue",
            BugHunt => "Bug Hunt",
            Secret => "Secret",
            BlackHoleThreat => "Black Hole Threat",
            SpaceRadiation => "Space Radiation",
            StrayComet => "Stray Comet",
            CosmicPlague => "Cosmic Plague",
            DoomsdayMachine => "Doomsday Machine",
            Recon => "Recon",
            SatelliteRetrieval => "Satellite Retrieval",
            TimeWarp => "Time Warp",
            Maelstrom => "Maelstrom",
        }
    }

    pub fn objective(self) -> &'static str {
        self.stage_objective(0)
    }

    pub fn stage_objective(self, stage: u8) -> &'static str {
        self.steps()
            .get(stage as usize)
            .map_or("", |step| step.0.label())
    }

    pub fn stage_total(self, stage: u8) -> u8 {
        self.steps().get(stage as usize).map_or(0, |step| step.1)
    }

    pub fn stages(self) -> usize {
        self.steps().len()
    }

    pub(crate) fn steps(self) -> &'static [Step] {
        use Goal::*;
        match self {
            Self::TargetPractice => &[Step(Bump, 8)],
            Self::ReentryTraining => &[Step(Reentry, 3)],
            Self::LaunchTraining => &[Step(Shot(crate::Shot::LaunchRamp), 3)],
            Self::Science => &[Step(Drop, 9)],
            Self::AlienMenace => &[Step(ReentryBank, 3), Step(Bump, 8)],
            Self::Rescue => &[
                Step(Bank(TargetBank::Booster), 3),
                Step(Shot(crate::Shot::Hyperspace), 1),
            ],
            Self::BugHunt => &[Step(Target, 15)],
            Self::Secret => &[
                Step(Shot(crate::Shot::YellowWormhole), 1),
                Step(Shot(crate::Shot::RedWormhole), 1),
                Step(Shot(crate::Shot::GreenWormhole), 1),
            ],
            Self::BlackHoleThreat => &[Step(LaunchBank, 3), Step(Shot(crate::Shot::BlackHole), 1)],
            Self::SpaceRadiation => &[Step(Bank(TargetBank::LeftHazard), 3), Step(Wormhole, 1)],
            Self::StrayComet => &[
                Step(Bank(TargetBank::RightHazard), 3),
                Step(Shot(crate::Shot::Hyperspace), 1),
            ],
            Self::CosmicPlague => &[Step(Spin, 75), Step(SpaceWarp, 1)],
            Self::DoomsdayMachine => &[Step(Outlane, 3)],
            Self::Recon => &[Step(AnyLane, 15)],
            Self::SatelliteRetrieval => &[Step(Satellite, 3)],
            Self::TimeWarp => &[Step(Rebound, 25), Step(Warp, 1)],
            Self::Maelstrom => &[
                Step(Drop, 3),
                Step(Spot, 3),
                Step(AnyLane, 5),
                Step(Refuel, 1),
                Step(Shot(crate::Shot::LaunchRamp), 1),
                Step(Spin, 1),
                Step(Wormhole, 1),
                Step(Shot(crate::Shot::Hyperspace), 1),
            ],
        }
    }

    pub(crate) fn award(self) -> (u64, u8) {
        use Mission::*;
        match self {
            TargetPractice | ReentryTraining | LaunchTraining => (500_000, 6),
            Science => (750_000, 9),
            AlienMenace | Rescue | BugHunt => (750_000, 7),
            Secret => (1_500_000, 10),
            BlackHoleThreat | SpaceRadiation | StrayComet => (1_000_000, 8),
            CosmicPlague => (1_750_000, 11),
            DoomsdayMachine | Recon | SatelliteRetrieval => (1_250_000, 9),
            TimeWarp => (2_000_000, 0),
            Maelstrom => (5_000_000, 18),
        }
    }
}
