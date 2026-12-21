use crate::{
    MissionStatus, Rank, Shot, Side, Spot, TICKS_PER_SECOND, Target, TargetBank, missions::Missions,
};

use crate::bonuses::Bonuses;

const BALLS: u8 = 3;
const FUEL_TICKS: u32 = 33 * TICKS_PER_SECOND;
const NUDGE_RESET_TICKS: u32 = 2 * TICKS_PER_SECOND;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillLevel {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
}

impl SkillLevel {
    pub(crate) const ALL: [Self; 6] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
    ];

    pub fn points(self) -> u64 {
        [15_000, 30_000, 75_000, 30_000, 15_000, 7_500][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableEvent {
    AttackBumper,
    SatelliteBumper,
    LaunchBumper,
    Slingshot,
    Target(Target),
    Shot(Shot),
    Reentry(Spot),
    Lane(Lane),
    Spinner(u8),
    SpaceWarp,
    Refuel(FuelRollover),
    SkillShot(SkillLevel),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Launch(Spot),
    Return(Side),
    Out(Side),
    Bonus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelRollover {
    OneSixth = 1,
    OneThird,
    Half,
    TwoThirds,
    FiveSixths,
    Full,
}

impl TableEvent {
    fn points(self) -> u64 {
        match self {
            Self::AttackBumper | Self::SatelliteBumper | Self::LaunchBumper | Self::Slingshot => {
                500
            }
            Self::Target(target) => target.points(),
            Self::Reentry(_) => 2_000,
            Self::Lane(Lane::Out(_)) => 20_000,
            Self::Lane(Lane::Bonus) => 10_000,
            Self::Lane(_) | Self::Refuel(_) => 500,
            Self::Spinner(turns) => 500 * u64::from(turns),
            Self::SpaceWarp => 10_000,
            Self::SkillShot(level) => level.points(),
            Self::Shot(Shot::LaunchRamp) => 5_000,
            Self::Shot(Shot::Hyperspace) => 10_000,
            Self::Shot(Shot::BlackHole) => 20_000,
            Self::Shot(Shot::GravityWell) => 50_000,
            Self::Shot(Shot::YellowWormhole | Shot::RedWormhole | Shot::GreenWormhole) => 2_500,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BallStatus {
    Ready(u8),
    Live(u8),
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BallReturn {
    Save,
    Replay,
    Extra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub score: u64,
    pub ball: BallStatus,
    pub tilted: bool,
    pub nudges: u8,
    pub ball_save: bool,
    pub skill_shot: Option<SkillLevel>,
    pub ramp_reflex_lit: bool,
    pub hyperspace_reflex_lit: bool,
    pub mission: MissionStatus,
    pub rank_cells: u8,
    pub rank: Rank,
    pub mission_stage: u8,
    pub fuel_seconds: u32,
    pub multiplier: u64,
    pub extra_balls: u8,
    pub extra_ball_lit: bool,
    pub center_post: bool,
    pub gravity_well: bool,
    pub wormhole_destination: Option<Shot>,
    pub replay: bool,
    pub banked_bonus: u64,
    pub bonus_lane_lit: bool,
    pub crash_bonus: u64,
    pub redeployed: bool,
    pub ball_return: Option<BallReturn>,
    pub jackpot_building: bool,
    pub attack_level: u8,
    pub launch_level: u8,
}

impl Status {
    pub fn guides_shot(self, shot: Shot) -> bool {
        use crate::mission_catalog::Goal;
        if shot == Shot::GravityWell {
            return self.gravity_well;
        }
        if self.tilted || self.fuel_seconds == 0 {
            return false;
        }
        match self.mission {
            MissionStatus::Ready(_) => shot == Shot::LaunchRamp,
            MissionStatus::Active { mission, .. } => match mission
                .steps()
                .get(usize::from(self.mission_stage))
                .map(|step| step.0)
            {
                Some(Goal::Shot(expected)) => shot == expected,
                Some(Goal::Wormhole) => matches!(
                    shot,
                    Shot::YellowWormhole | Shot::RedWormhole | Shot::GreenWormhole
                ),
                Some(Goal::Warp) => matches!(shot, Shot::LaunchRamp | Shot::Hyperspace),
                _ => false,
            },
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    score: u64,
    crash_bonus: u64,
    ball_return: Option<BallReturn>,
    ball: BallStatus,
    tilted: bool,
    skill_shot: Option<SkillLevel>,
    fuel: u32,
    fuel_targets: u16,
    nudge_window: u32,
    nudges: u8,
    missions: Missions,
    bonuses: Bonuses,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            score: 0,
            crash_bonus: 0,
            ball_return: None,
            ball: BallStatus::Ready(BALLS),
            tilted: false,
            skill_shot: None,
            fuel: 0,
            fuel_targets: 0,
            nudge_window: 0,
            nudges: 0,
            missions: Missions::default(),
            bonuses: Bonuses::default(),
        }
    }
}

impl Run {
    pub fn status(self) -> Status {
        Status {
            score: self.score,
            ball: self.ball,
            tilted: self.tilted,
            nudges: self.nudges,
            ball_save: self.scoring() && self.bonuses.deployment_lit(),
            skill_shot: self.skill_shot,
            ramp_reflex_lit: self.scoring() && self.bonuses.ramp_reflex_lit(),
            hyperspace_reflex_lit: self.scoring() && self.bonuses.hyperspace_reflex_lit(),
            mission: self.missions.status,
            rank_cells: self.missions.rank_cells,
            rank: self.missions.rank,
            mission_stage: self.missions.stage,
            fuel_seconds: self.fuel.div_ceil(TICKS_PER_SECOND),
            multiplier: self.bonuses.multiplier(),
            extra_balls: self.bonuses.extra_balls,
            extra_ball_lit: self.bonuses.extra_ball_lit(),
            center_post: self.center_post(),
            gravity_well: self.gravity_well(),
            wormhole_destination: self.bonuses.destination,
            replay: self.bonuses.replay(),
            banked_bonus: self.bonuses.banked,
            bonus_lane_lit: self.bonuses.bonus_lane_lit,
            crash_bonus: self.crash_bonus,
            redeployed: self.ball_return == Some(BallReturn::Save),
            ball_return: self.ball_return,
            jackpot_building: self.bonuses.jackpot_building(),
            attack_level: self.bonuses.attack_level(),
            launch_level: self.bonuses.launch_level(),
        }
    }

    pub fn start_ball(&mut self) -> bool {
        let BallStatus::Ready(left) = self.ball else {
            return false;
        };
        self.ball = BallStatus::Live(left);
        self.crash_bonus = 0;
        self.ball_return = None;
        self.fuel = FUEL_TICKS;
        self.tilted = false;
        self.skill_shot = None;
        self.nudges = 0;
        self.nudge_window = 0;
        true
    }

    pub fn drain(&mut self) {
        let BallStatus::Live(left) = self.ball else {
            return;
        };
        let (saved, bonus) = self.bonuses.drain(self.tilted);
        self.ball_return = saved;
        self.nudges = 0;
        self.score += bonus;
        self.crash_bonus = bonus;
        self.ball = if saved.is_some() {
            BallStatus::Ready(left)
        } else if left > 1 {
            BallStatus::Ready(left - 1)
        } else {
            BallStatus::GameOver
        };
        self.fuel = 0;
        self.fuel_targets = 0;
        self.missions.clear_ball();
    }

    pub(crate) fn arm_ramp_reflex(&mut self) {
        if self.scoring() {
            self.bonuses.arm_ramp_reflex();
        }
    }

    pub fn hit(&mut self, event: TableEvent) {
        if !self.scoring() || (event == TableEvent::Shot(Shot::GravityWell) && !self.gravity_well())
        {
            return;
        }
        match event {
            TableEvent::SkillShot(level) => {
                if self.skill_shot.is_some() {
                    return;
                }
                self.skill_shot = Some(level);
                self.fuel = FUEL_TICKS;
            }
            TableEvent::Target(target) if target.bank == TargetBank::Fuel => {
                self.fuel_targets |= target.spot.bit();
                if self.fuel_targets == 0b111 {
                    self.fuel = FUEL_TICKS;
                    self.fuel_targets = 0;
                }
            }
            TableEvent::Target(target) if self.target_down(target) => return,
            TableEvent::Refuel(level) => {
                self.fuel = self
                    .fuel
                    .max(FUEL_TICKS * level as u32 / FuelRollover::Full as u32);
            }
            TableEvent::Lane(Lane::Bonus) => self.fuel = FUEL_TICKS,
            _ => {}
        }
        let (mission_points, accepted) = self.missions.on(event, self.fuel > 0);
        self.score += mission_points;
        if accepted {
            return;
        }
        self.score += self.bonuses.on(event, event.points());
        if mission_points > 0
            && !matches!(
                (self.missions.status, event),
                (
                    MissionStatus::Complete {
                        mission: crate::Mission::TimeWarp,
                        ..
                    },
                    TableEvent::Shot(Shot::Hyperspace)
                )
            )
        {
            self.bonuses.bonus_lane_lit = true;
        }
    }

    pub fn tick(&mut self) {
        if !matches!(self.ball, BallStatus::Live(_)) {
            return;
        }
        self.bonuses.tick();
        self.fuel = self.fuel.saturating_sub(1);
        if self.fuel == 0 {
            self.missions.expire();
        } else {
            self.missions.check_setup(|mission| match mission {
                crate::Mission::AlienMenace => self.bonuses.attack_level() > 0,
                crate::Mission::Rescue => self.bonuses.flags_lit(),
                crate::Mission::BlackHoleThreat => self.bonuses.launch_level() > 0,
                _ => true,
            });
        }
        self.nudge_window = self.nudge_window.saturating_sub(1);
        if self.nudge_window == 0 {
            self.nudges = 0;
        }
    }

    pub fn nudge(&mut self) -> bool {
        if !self.scoring() {
            return false;
        }
        self.nudges += 1;
        self.nudge_window = NUDGE_RESET_TICKS;
        if self.nudges == 3 {
            self.tilted = true;
            self.missions.expire();
        }
        !self.tilted
    }

    /// Preview the next useful contact without consuming a target or award.
    pub fn guides(&self, event: TableEvent) -> bool {
        if (self.tilted && matches!(self.ball, BallStatus::Live(_)))
            || self.ball == BallStatus::GameOver
        {
            return false;
        }
        if let TableEvent::Shot(shot) = event {
            return self.status().guides_shot(shot);
        }
        match self.missions.status {
            MissionStatus::Active { .. } => self.missions.advances(event),
            MissionStatus::Ready(_) | MissionStatus::Expired if self.fuel == 0 => matches!(
                event,
                TableEvent::Refuel(_)
                    | TableEvent::Lane(Lane::Bonus)
                    | TableEvent::Target(Target {
                        bank: TargetBank::Fuel,
                        ..
                    })
            ),
            MissionStatus::Ready(_) => false,
            _ => matches!(
                event,
                TableEvent::Target(Target {
                    bank: TargetBank::Mission,
                    ..
                })
            ),
        }
    }

    pub fn lit(self, target: Target) -> bool {
        if target.bank == TargetBank::Fuel {
            self.fuel_targets & target.spot.bit() != 0
        } else {
            self.missions.lit(target) || self.bonuses.lit(target)
        }
    }

    pub(crate) fn target_down(self, target: Target) -> bool {
        target.science_mask() != 0 && self.missions.lit(target)
    }

    pub(crate) fn arm_deployment(&mut self) {
        self.bonuses.arm_deployment();
    }

    pub(crate) fn wormhole_exit(self, shot: Shot) -> Option<Shot> {
        if self.scoring() && shot.is_wormhole() {
            self.bonuses
                .destination
                .filter(|&destination| destination != shot)
        } else {
            None
        }
    }

    pub(crate) fn gravity_well(self) -> bool {
        self.scoring() && self.bonuses.gravity_well
    }

    pub(crate) fn center_post(self) -> bool {
        self.scoring() && self.bonuses.center_post()
    }

    pub(crate) fn kickback(&mut self, side: Side) -> bool {
        self.scoring() && self.bonuses.kickback(side)
    }

    pub(crate) fn tilted(self) -> bool {
        self.tilted
    }

    fn scoring(self) -> bool {
        !self.tilted && matches!(self.ball, BallStatus::Live(_))
    }
}
