//! Keep presentation time in simulation ticks so pausing freezes the
//! playfield, including the trail, score burst and illuminated apron.
use pinball_core::{
    GateTarget, HyperspaceAward, Lane, MissionStatus, Nudge, Rank, Shot, Side, Status,
    TICKS_PER_SECOND, Table, TableEvent,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Selected,
    Started,
    Stage,
    Complete(u64),
    Promoted(Rank),
    Multiplier(u64),
    Attack(u8),
    Launch(u8),
    Kickback,
    Combo,
    Jackpot(u64),
    Extra,
    Replay,
    Shield,
    Well,
    Outlanes,
    Bonus,
}

impl Notice {
    fn mission(before: Status, after: Status) -> Option<Self> {
        if after.rank as u8 > before.rank as u8 {
            return Some(Self::Promoted(after.rank));
        }
        if after.mission == before.mission {
            return None;
        }
        match after.mission {
            MissionStatus::Complete { points, .. } => Some(Self::Complete(points)),
            MissionStatus::Ready(_) => Some(Self::Selected),
            MissionStatus::Active { .. } if matches!(before.mission, MissionStatus::Ready(_)) => {
                Some(Self::Started)
            }
            MissionStatus::Active { .. } if after.mission_stage > before.mission_stage => {
                Some(Self::Stage)
            }
            _ => None,
        }
    }

    fn feature(before: Status, after: Status, contact: TableEvent) -> Option<Self> {
        match contact {
            TableEvent::Shot(Shot::Hyperspace)
                if before.next_hyperspace == HyperspaceAward::Jackpot =>
            {
                Some(Self::Jackpot(before.jackpot))
            }
            TableEvent::Lane(Lane::Out(_)) if before.lane_lit(contact) => Some(Self::Kickback),
            TableEvent::Lane(Lane::Bonus) if before.bonus_lane_lit => Some(Self::Bonus),
            _ if after.attack_level > before.attack_level => Some(Self::Attack(after.attack_level)),
            _ if after.launch_level > before.launch_level => Some(Self::Launch(after.launch_level)),
            _ if after.multiplier > before.multiplier => Some(Self::Multiplier(after.multiplier)),
            _ if after.gravity_well && !before.gravity_well => Some(Self::Well),
            _ if after.extra_ball_lit && !before.extra_ball_lit => Some(Self::Outlanes),
            _ if after.center_post && !before.center_post => Some(Self::Shield),
            _ if after.replay && !before.replay => Some(Self::Replay),
            _ => None,
        }
    }

    fn earned(before: Status, after: Status, contact: TableEvent) -> Option<Self> {
        if after.combo.complete() && !before.combo.complete() {
            return Some(Self::Combo);
        }
        if after.extra_balls > before.extra_balls {
            return Some(Self::Extra);
        }
        Self::mission(before, after).or_else(|| Self::feature(before, after, contact))
    }

    fn priority(self) -> u8 {
        match self {
            Self::Promoted(_)
            | Self::Complete(_)
            | Self::Combo
            | Self::Jackpot(_)
            | Self::Extra => 3,
            Self::Selected | Self::Kickback => 1,
            _ => 2,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Motion {
    pub tail: [(f32, f32); 6],
    pub flash: u8,
    pub points: u64,
    pub contact: (f32, f32),
    pub hit: Option<TableEvent>,
    pub skill_ticks: u32,
    pub notice: Option<Notice>,
    pub notice_ticks: u32,
    pub bank_return: Option<(GateTarget, u32)>,
    pub nudge: Option<(Nudge, u32)>,
}

impl Motion {
    pub const DURATION: u32 = TICKS_PER_SECOND * 3 / 2;
    pub const NUDGE_TICKS: u32 = TICKS_PER_SECOND / 2;

    pub fn sample(&mut self, state: &Table, (previous, contact): (Status, Option<TableEvent>)) {
        self.tail.rotate_left(1);
        self.tail[5] = state.position();
        self.follow_return(*state);
        self.nudge = self
            .nudge
            .and_then(|(dir, left)| left.checked_sub(1).map(|n| (dir, n)));
        self.flash = self.flash.saturating_sub(1);
        self.skill_ticks = self.skill_ticks.saturating_sub(1);
        self.notice_ticks = self.notice_ticks.saturating_sub(1);
        if self.notice_ticks == 0 {
            self.notice = None;
        }
        let Some(hit) = contact else { return };
        let current = state.status();
        if current.score <= previous.score || !state.is_live() {
            return;
        }
        if current.skill_shot != previous.skill_shot {
            self.skill_ticks = 2 * TICKS_PER_SECOND;
        }
        self.points = current.score - previous.score;
        self.flash = 48;
        self.contact = state.position();
        self.hit = Some(hit);
        if let Some(new) = Notice::earned(previous, current, hit)
            && self
                .notice
                .is_none_or(|old| new.priority() >= old.priority())
        {
            self.notice_ticks = Self::DURATION;
            self.notice = Some(new);
        }
    }

    // Keep the catch cue visible through the bank, beyond the fraction
    // of a second when the ball is on the ramp and the gate can move.
    fn follow_return(&mut self, table: Table) {
        match table.active_shot() {
            Some(Shot::LaunchRamp) => {
                self.bank_return = table
                    .upcoming_gate()
                    .filter(|gate| gate.open)
                    .map(|gate| (gate.target, 5 * TICKS_PER_SECOND));
            }
            None if self.bank_return.is_some()
                && self.cradle(table).is_none()
                && !table.recovering() =>
            {
                self.bank_return = self
                    .bank_return
                    .and_then(|(bank, left)| left.checked_sub(1).map(|ticks| (bank, ticks)));
            }
            _ => self.bank_return = None,
        }
    }

    /// A slow ball at the hinge with the bat raised is ready to aim.
    pub fn cradle(self, table: Table) -> Option<Side> {
        let (x, y) = table.position();
        if !table.is_live()
            || y < 390.
            || self
                .tail
                .iter()
                .any(|&(px, py)| (px - x).abs() + (py - y).abs() > 0.01)
        {
            return None;
        }
        let bats = table.flippers();
        [Side::Left, Side::Right].into_iter().find(|&side| {
            let bat = bats[side as usize];
            bat.raised && (x - bat.pivot.0).abs() < 10. && y < bat.pivot.1
        })
    }
}
