use crate::{Lane, Mission, Rank, Shot, TableEvent, Target, TargetBank, mission_catalog::Goal};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MissionStatus {
    #[default]
    Choose,
    Ready(Mission),
    Active {
        mission: Mission,
        remaining: u8,
    },
    Complete {
        mission: Mission,
        points: u64,
    },
    Expired,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Missions {
    pub(crate) status: MissionStatus,
    pub(crate) rank: Rank,
    pub(crate) rank_cells: u8,
    pub(crate) stage: u8,
    selected: u8,
    pub(crate) protect_selection: bool,
    pub(crate) hits: u16,
    pub(crate) dropped: u16,
}

impl Missions {
    pub(crate) fn on(&mut self, event: TableEvent, fueled: bool) -> (u64, bool) {
        if fueled && self.status == MissionStatus::Expired {
            self.status = MissionStatus::Choose;
            self.stage = 0;
        }
        if let MissionStatus::Active { mission, remaining } = self.status {
            return (self.advance((mission, remaining), event), false);
        }
        match event {
            TableEvent::Target(Target {
                bank: TargetBank::Mission,
                spot,
            }) if !self.protect_selection => {
                self.selected |= spot.bit() as u8;
                let slot = if self.selected == 0b111 {
                    self.selected = 0;
                    3
                } else {
                    spot as usize
                };
                self.status = MissionStatus::Ready(self.rank.board()[slot]);
            }
            TableEvent::Shot(Shot::LaunchRamp) if fueled => {
                if let MissionStatus::Ready(mission) = self.status {
                    self.selected = 0;
                    self.protect_selection = false;
                    self.dropped = 0;
                    self.begin_stage(mission, 0);
                    return (self.rank.acceptance_points(), true);
                }
            }
            _ => {}
        }
        (0, false)
    }

    fn begin_stage(&mut self, mission: Mission, stage: u8) {
        self.stage = stage;
        self.hits = 0;
        self.status = MissionStatus::Active {
            mission,
            remaining: mission.steps()[stage as usize].1,
        };
    }

    fn advance(&mut self, (mission, remaining): (Mission, u8), event: TableEvent) -> u64 {
        let goal = mission.steps()[self.stage as usize].0;
        let count = self.count(goal, event);
        if count == 0 {
            return 0;
        }
        if remaining > count {
            self.status = MissionStatus::Active {
                mission,
                remaining: remaining - count,
            };
            return 0;
        }
        let stage = self.stage + 1;
        if usize::from(stage) < mission.steps().len() {
            self.begin_stage(mission, stage);
            return 0;
        }
        let points = self.award(mission, event);
        self.status = MissionStatus::Complete { mission, points };
        self.dropped = 0;
        points
    }

    fn award(&mut self, mission: Mission, event: TableEvent) -> u64 {
        let (points, cells) = mission.award();
        if mission != Mission::TimeWarp {
            self.add_rank_progress(cells);
        } else if event == TableEvent::Shot(Shot::Hyperspace) {
            self.rank = self.rank.shift(-1);
        } else {
            self.rank = self.rank.shift(1);
            self.add_rank_progress(12);
        }
        points
    }

    fn add_rank_progress(&mut self, cells: u8) {
        if self.rank == Rank::FleetAdmiral {
            self.rank_cells = 0;
            return;
        }
        self.rank_cells += cells;
        if self.rank_cells >= self.rank.required() {
            self.rank = self.rank.shift(1);
            self.rank_cells = 0;
        }
    }

    pub(crate) fn advances(mut self, event: TableEvent) -> bool {
        let MissionStatus::Active { mission, .. } = self.status else {
            return false;
        };
        let goal = mission.steps()[usize::from(self.stage)].0;
        self.count(goal, event) > 0
    }

    fn count(&mut self, goal: Goal, event: TableEvent) -> u8 {
        match (goal, event) {
            (Goal::Bump, TableEvent::AttackBumper | TableEvent::SatelliteBumper)
            | (Goal::Reentry, TableEvent::Reentry(_))
            | (Goal::Target, TableEvent::Target(_))
            | (
                Goal::Spot,
                TableEvent::Target(Target {
                    bank:
                        TargetBank::Mission
                        | TargetBank::Fuel
                        | TargetBank::LeftHazard
                        | TargetBank::RightHazard,
                    ..
                }),
            )
            | (
                Goal::Wormhole,
                TableEvent::Shot(Shot::RedWormhole | Shot::YellowWormhole | Shot::GreenWormhole),
            )
            | (Goal::SpaceWarp, TableEvent::SpaceWarp)
            | (Goal::Outlane, TableEvent::Lane(Lane::Out(_)))
            | (Goal::AnyLane, TableEvent::Lane(_) | TableEvent::Reentry(_))
            | (Goal::Satellite, TableEvent::SatelliteBumper)
            | (Goal::Rebound, TableEvent::Slingshot)
            | (Goal::Warp, TableEvent::Shot(Shot::LaunchRamp | Shot::Hyperspace))
            | (Goal::Refuel, TableEvent::Refuel(_) | TableEvent::Shot(Shot::LaunchRamp)) => 1,
            (Goal::Shot(expected), TableEvent::Shot(actual)) => u8::from(expected == actual),
            (Goal::Spin, TableEvent::Spinner(turns)) => turns,
            (Goal::ReentryBank, TableEvent::Reentry(spot))
            | (Goal::LaunchBank, TableEvent::Lane(Lane::Launch(spot))) => {
                u8::from(mark(&mut self.hits, spot.bit()))
            }
            (Goal::Bank(expected), TableEvent::Target(target)) if target.bank == expected => {
                if expected == TargetBank::Booster {
                    self.dropped |= target.science_mask();
                }
                u8::from(mark(&mut self.hits, target.spot.bit()))
            }
            (Goal::Drop, TableEvent::Target(target)) => {
                u8::from(mark(&mut self.dropped, target.science_mask()))
            }
            _ => 0,
        }
    }

    pub(crate) fn lit(self, target: Target) -> bool {
        match target.bank {
            TargetBank::Mission => {
                self.selected as u16 & target.spot.bit() != 0
                    || matches!(self.status, MissionStatus::Ready(mission) if mission == self.rank.board()[3])
            }
            _ => target.is_down(self.dropped),
        }
    }

    pub(crate) fn check_setup(&mut self, lit: impl FnOnce(Mission) -> bool) {
        if self.stage == 1
            && let MissionStatus::Active { mission, .. } = self.status
            && !lit(mission)
        {
            self.dropped = 0;
            self.begin_stage(mission, 0);
        }
    }

    pub(crate) fn expire(&mut self) {
        if matches!(self.status, MissionStatus::Active { .. }) {
            self.status = MissionStatus::Expired;
            self.dropped = 0;
        }
    }

    pub(crate) fn finish_ball(&mut self, another_ball: bool) {
        // A live objective owns its distinct hits and lowered plates. Clearing
        // either here would let the next ball count the same target twice.
        if another_ball
            && matches!(
                self.status,
                MissionStatus::Ready(_) | MissionStatus::Active { .. }
            )
        {
            return;
        }
        *self = Self {
            rank: self.rank,
            rank_cells: self.rank_cells,
            ..Self::default()
        };
    }
}

fn mark(bits: &mut u16, bit: u16) -> bool {
    let fresh = bit != 0 && *bits & bit == 0;
    *bits |= bit;
    fresh
}
