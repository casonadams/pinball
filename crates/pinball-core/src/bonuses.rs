use crate::{
    BallReturn, Lane, Mission, Shot, Side, TICKS_PER_SECOND, TableEvent, Target, TargetBank,
};

const BASE_CRASH_BONUS: u64 = 10_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HyperspaceAward {
    #[default]
    Points,
    Jackpot,
    CenterPost,
    ExtraBall,
    GravityWell,
}

impl HyperspaceAward {
    pub const LADDER: [Self; 5] = [
        Self::Points,
        Self::Jackpot,
        Self::CenterPost,
        Self::ExtraBall,
        Self::GravityWell,
    ];

    pub(crate) fn value(self, jackpot: u64) -> u64 {
        match self {
            Self::Points => 10_000,
            Self::Jackpot => jackpot,
            Self::CenterPost => 20_000,
            Self::ExtraBall => 50_000,
            Self::GravityWell => 150_000,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BumperBank {
    lanes: u16,
    level: u8,
    clock: u32,
}

impl BumperBank {
    fn shift(&mut self, side: Side) {
        self.lanes = match side {
            Side::Left => (self.lanes >> 1 | self.lanes << 2) & 7,
            Side::Right => (self.lanes << 1 | self.lanes >> 2) & 7,
        };
    }

    fn cross(&mut self, spot: crate::Spot) {
        self.lanes |= spot.bit();
        if self.lanes == 7 {
            self.upgrade();
        }
    }

    fn upgrade(&mut self) {
        self.lanes = 0;
        self.level = (self.level + 1).min(3);
        self.clock = 60 * TICKS_PER_SECOND;
    }

    fn tick(&mut self) {
        self.clock = self.clock.saturating_sub(1);
        if self.clock == 0 && self.level > 0 {
            self.level -= 1;
            self.clock = 60 * TICKS_PER_SECOND;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bonuses {
    pub(crate) chain: crate::combo::Chain,
    pub(crate) extra_balls: u8,
    pub(crate) banked: u64,
    pub(crate) bonus_lane_lit: bool,
    multiplier: u8,
    multiplier_clock: u32,
    pub(crate) multiplier_bank: u16,
    medal_bank: u16,
    medal_level: u8,
    medal_clock: u32,
    pub(crate) jackpot: u64,
    booster_bank: u16,
    flags_clock: u32,
    jackpot_clock: u32,
    bonus_clock: u32,
    bonus_hold: bool,
    attack: BumperBank,
    launch: BumperBank,
    hyperspace_level: u8,
    pub(crate) gravity_well: bool,
    hyperspace_clock: u32,
    replay_clock: u32,
    deployment_clock: u32,
    save_spent: bool,
    pub(crate) skill_spent: bool,
    ramp_reflex_clock: u32,
    hyperspace_reflex_clock: u32,
    extra_clock: u32,
    post_clock: u32,
    pub(crate) kickbacks: [bool; 2],
    hazards: [u16; 2],
    pub(crate) destination: Option<Shot>,
}

impl Default for Bonuses {
    fn default() -> Self {
        Self {
            chain: crate::combo::Chain::default(),
            extra_balls: 0,
            banked: 0,
            bonus_lane_lit: false,
            multiplier: 0,
            multiplier_clock: 0,
            multiplier_bank: 0,
            medal_bank: 0,
            medal_level: 0,
            medal_clock: 0,
            jackpot: 20_000,
            booster_bank: 0,
            flags_clock: 0,
            jackpot_clock: 0,
            bonus_clock: 0,
            bonus_hold: false,
            attack: BumperBank::default(),
            launch: BumperBank::default(),
            hyperspace_level: 0,
            gravity_well: false,
            hyperspace_clock: 0,
            replay_clock: 0,
            deployment_clock: 0,
            save_spent: false,
            skill_spent: false,
            ramp_reflex_clock: 0,
            hyperspace_reflex_clock: 0,
            extra_clock: 0,
            post_clock: 0,
            kickbacks: [true; 2],
            hazards: [0; 2],
            destination: None,
        }
    }
}

impl Bonuses {
    pub(crate) fn shift_lanes(&mut self, side: Side) {
        self.attack.shift(side);
        self.launch.shift(side);
    }

    // A mission counts distinct physical crossings. Steering the inserts
    // may leave the matching bank dark even after all three have been hit.
    pub(crate) fn qualify_bank(&mut self, mission: Mission) {
        match mission {
            Mission::AlienMenace if self.attack.level == 0 => self.attack.upgrade(),
            Mission::BlackHoleThreat if self.launch.level == 0 => self.launch.upgrade(),
            _ => {}
        }
    }

    pub(crate) fn lane_lights(self) -> [u16; 2] {
        [self.attack.lanes, self.launch.lanes]
    }

    pub(crate) fn multiplier(self) -> u64 {
        [1, 2, 3, 5, 10][self.multiplier as usize]
    }

    pub(crate) fn replay(self) -> bool {
        self.replay_clock > 0
    }

    pub(crate) fn arm_deployment(&mut self) {
        if !self.save_spent {
            self.deployment_clock = 5 * TICKS_PER_SECOND;
        }
    }

    pub(crate) fn deployment_lit(self) -> bool {
        self.deployment_clock > 0
    }

    pub(crate) fn extra_ball_lit(self) -> bool {
        self.extra_clock > 0
    }

    pub(crate) fn center_post(self) -> bool {
        self.post_clock > 0
    }

    pub(crate) fn attack_level(self) -> u8 {
        self.attack.level
    }

    pub(crate) fn flags_lit(self) -> bool {
        self.flags_clock > 0
    }

    pub(crate) fn jackpot_building(self) -> bool {
        self.jackpot_clock > 0
    }

    pub(crate) fn launch_level(self) -> u8 {
        self.launch.level
    }

    const REFLEX_POINTS: u64 = 25_000;
    const REFLEX_TICKS: u32 = 5 * TICKS_PER_SECOND;

    pub(crate) fn ramp_reflex_lit(&self) -> bool {
        self.ramp_reflex_clock > 0
    }

    pub(crate) fn hyperspace_reflex_lit(&self) -> bool {
        self.hyperspace_reflex_clock > 0
    }

    pub(crate) fn arm_ramp_reflex(&mut self) {
        self.ramp_reflex_clock = Self::REFLEX_TICKS;
    }

    pub(crate) fn on(&mut self, event: TableEvent, base: u64) -> u64 {
        if event == TableEvent::Lane(Lane::Bonus) && std::mem::take(&mut self.bonus_lane_lit) {
            return self.crash_bonus();
        }
        if event == TableEvent::Shot(Shot::LaunchRamp) && self.ramp_reflex_lit() {
            return Self::REFLEX_POINTS;
        }
        let hyperspace_reflex = if event == TableEvent::Shot(Shot::Hyperspace)
            && std::mem::replace(&mut self.hyperspace_reflex_clock, Self::REFLEX_TICKS) > 0
        {
            Self::REFLEX_POINTS
        } else {
            0
        };
        let multiplier = self.multiplier();
        let collecting_jackpot = event == TableEvent::Shot(Shot::Hyperspace)
            && self.next_hyperspace() == HyperspaceAward::Jackpot;
        let points = self.field_points(event, base);
        if self.jackpot_clock > 0 && !collecting_jackpot {
            self.jackpot = (self.jackpot + points).min(10_000_000);
        }
        if self.bonus_clock > 0 && !collecting_jackpot {
            self.banked = (self.banked + points).min(5_000_000);
        }
        hyperspace_reflex
            + if collecting_jackpot {
                points
            } else {
                points * multiplier
            }
    }

    fn field_points(&mut self, event: TableEvent, base: u64) -> u64 {
        match event {
            TableEvent::SkillShot(_) => {
                self.skill_spent = true;
                self.arm_ramp_reflex();
                self.hyperspace_reflex_clock = Self::REFLEX_TICKS;
                base
            }
            TableEvent::Shot(Shot::Hyperspace) => self.hyperspace(),
            TableEvent::Shot(Shot::GravityWell) => {
                self.gravity_well = false;
                base
            }
            TableEvent::AttackBumper | TableEvent::SatelliteBumper => {
                base * (1 << self.attack.level)
            }
            TableEvent::LaunchBumper => base * (1 << self.launch.level),
            TableEvent::Reentry(spot) => {
                self.attack.cross(spot);
                base
            }
            TableEvent::Lane(Lane::Launch(spot)) => {
                self.launch.cross(spot);
                base
            }
            TableEvent::Lane(Lane::Out(_)) if self.extra_ball_lit() => {
                self.extra_clock = 0;
                self.extra_balls = self.extra_balls.saturating_add(1);
                base
            }
            TableEvent::Target(target) => base + self.target(target),
            TableEvent::Spinner(_) if self.flags_clock > 0 => base * 2,
            TableEvent::Shot(shot) if shot.is_wormhole() => match self.destination.take() {
                Some(destination) if destination == shot => {
                    self.replay_clock = 4 * TICKS_PER_SECOND;
                    5_000
                }
                Some(_) => 7_500,
                None => base,
            },
            _ => base,
        }
    }

    pub(crate) fn next_hyperspace(self) -> HyperspaceAward {
        HyperspaceAward::LADDER[self.hyperspace_level as usize]
    }

    fn hyperspace(&mut self) -> u64 {
        let award = self.next_hyperspace();
        let points = award.value(self.jackpot);
        self.hyperspace_level += 1;
        self.hyperspace_clock = 60 * TICKS_PER_SECOND;
        match award {
            HyperspaceAward::Points => {}
            HyperspaceAward::Jackpot => self.jackpot = 20_000,
            HyperspaceAward::CenterPost => self.post_clock = 10 * TICKS_PER_SECOND,
            HyperspaceAward::ExtraBall => self.extra_clock = 60 * TICKS_PER_SECOND,
            HyperspaceAward::GravityWell => {
                self.hyperspace_level = 0;
                self.gravity_well = true;
            }
        }
        points
    }

    fn target(&mut self, target: Target) -> u64 {
        match target.bank {
            TargetBank::Booster => {
                self.booster_bank |= target.spot.bit();
                if self.booster_bank == 7 {
                    self.booster_bank = 0;
                    let window = 60 * TICKS_PER_SECOND;
                    if self.flags_clock == 0 {
                        self.flags_clock = window;
                    } else if self.jackpot_clock == 0 {
                        self.jackpot_clock = window;
                    } else if self.bonus_clock == 0 {
                        self.bonus_clock = window;
                    } else {
                        self.bonus_hold = true;
                    }
                }
            }
            TargetBank::Medal => {
                self.medal_bank |= target.spot.bit();
                if self.medal_bank == 7 {
                    self.medal_bank = 0;
                    self.medal_level = (self.medal_level + 1).min(3);
                    self.medal_clock = 30 * TICKS_PER_SECOND;
                    return match self.medal_level {
                        1 => 10_000,
                        2 => 50_000,
                        _ => {
                            self.extra_balls = self.extra_balls.saturating_add(1);
                            0
                        }
                    };
                }
            }
            TargetBank::Multiplier => {
                self.multiplier_bank |= target.spot.bit();
                if self.multiplier_bank == 7 {
                    self.multiplier_bank = 0;
                    self.multiplier = (self.multiplier + 1).min(4);
                    self.multiplier_clock = 30 * TICKS_PER_SECOND;
                }
            }
            TargetBank::LeftHazard | TargetBank::RightHazard => {
                let index = usize::from(target.bank == TargetBank::RightHazard);
                self.hazards[index] |= target.spot.bit();
                if self.hazards[index] == 7 {
                    self.hazards[index] = 0;
                    self.kickbacks[index] = true;
                }
            }
            TargetBank::Destination => {
                self.destination = Some(Shot::WORMHOLES[target.spot as usize]);
            }
            _ => {}
        }
        0
    }

    pub(crate) fn lit(self, target: Target) -> bool {
        match target.bank {
            TargetBank::Multiplier => self.multiplier_bank & target.spot.bit() != 0,
            TargetBank::Medal => self.medal_bank & target.spot.bit() != 0,
            TargetBank::Booster => self.booster_bank & target.spot.bit() != 0,
            TargetBank::LeftHazard => self.hazards[0] & target.spot.bit() != 0,
            TargetBank::RightHazard => self.hazards[1] & target.spot.bit() != 0,
            TargetBank::Destination => {
                self.destination == Some(Shot::WORMHOLES[target.spot as usize])
            }
            _ => false,
        }
    }

    pub(crate) fn kickback(&mut self, side: Side) -> bool {
        std::mem::take(&mut self.kickbacks[side.index()])
    }

    pub(crate) fn tick(&mut self) {
        self.chain.tick();
        self.attack.tick();
        self.launch.tick();
        self.replay_clock = self.replay_clock.saturating_sub(1);
        self.deployment_clock = self.deployment_clock.saturating_sub(1);
        self.ramp_reflex_clock = self.ramp_reflex_clock.saturating_sub(1);
        self.hyperspace_reflex_clock = self.hyperspace_reflex_clock.saturating_sub(1);
        self.extra_clock = self.extra_clock.saturating_sub(1);
        self.flags_clock = self.flags_clock.saturating_sub(1);
        self.jackpot_clock = self.jackpot_clock.saturating_sub(1);
        self.bonus_clock = self.bonus_clock.saturating_sub(1);
        self.post_clock = self.post_clock.saturating_sub(1);
        self.multiplier_clock = self.multiplier_clock.saturating_sub(1);
        if self.multiplier_clock == 0 && self.multiplier > 0 {
            self.multiplier -= 1;
            self.multiplier_clock = 30 * TICKS_PER_SECOND;
        }
        self.medal_clock = self.medal_clock.saturating_sub(1);
        if self.medal_clock == 0 && self.medal_level > 0 {
            self.medal_level -= 1;
            self.medal_clock = 30 * TICKS_PER_SECOND;
        }
        self.hyperspace_clock = self.hyperspace_clock.saturating_sub(1);
        if self.hyperspace_clock == 0 && self.hyperspace_level > 0 {
            self.hyperspace_level -= 1;
            self.hyperspace_clock = 60 * TICKS_PER_SECOND;
        }
    }

    fn crash_bonus(self) -> u64 {
        BASE_CRASH_BONUS + self.banked
    }

    fn ball_return(self, tilted: bool) -> Option<BallReturn> {
        match (tilted, self.deployment_lit(), self.replay()) {
            (false, true, _) => Some(BallReturn::Save),
            (false, _, true) => Some(BallReturn::Replay),
            _ if self.extra_balls > 0 => Some(BallReturn::Extra),
            _ => None,
        }
    }

    pub(crate) fn drain(&mut self, tilted: bool) -> (Option<BallReturn>, u64) {
        let outcome = self.ball_return(tilted);
        let redeploy = outcome == Some(BallReturn::Save);
        let replay = redeploy || outcome == Some(BallReturn::Replay);
        let points = if tilted || replay {
            0
        } else {
            self.crash_bonus()
        };
        *self = Self {
            extra_balls: self.extra_balls - u8::from(outcome == Some(BallReturn::Extra)),
            // Identical launch inputs produce identical paths. Do not let a
            // saved ball re-arm its own protection and loop forever.
            save_spent: redeploy || (replay && self.save_spent),
            skill_spent: replay && self.skill_spent,
            replay_clock: if redeploy { self.replay_clock } else { 0 },
            banked: if replay || (!tilted && self.bonus_hold) {
                self.banked
            } else {
                0
            },
            jackpot: self.jackpot,
            ..Self::default()
        };
        (outcome, points)
    }

    // Keep only the feature the mission depends on. Its remaining time
    // freezes at the plunger and resumes without a fresh 60-second window.
    pub(crate) fn resume_setup(&mut self, previous: Self, setup: (Mission, u8)) {
        match setup {
            (Mission::AlienMenace, 1) => self.attack = previous.attack,
            (Mission::BlackHoleThreat, 1) => self.launch = previous.launch,
            (Mission::Rescue, _) => {
                self.booster_bank = previous.booster_bank;
                self.flags_clock = previous.flags_clock;
            }
            _ => {}
        }
    }
}
