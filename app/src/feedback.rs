//! Keep presentation time in simulation ticks so pausing freezes the
//! playfield, including the trail, score burst and illuminated apron.
use crate::guidance::{self, Aim};
use pinball_core::{
    GateTarget, HyperspaceAward, LAUNCH_RAIL, Lane, MissionStatus, Nudge, Rank, SKILL_EXIT_Y, Shot,
    Side, Status, TICKS_PER_SECOND, Table, TableEvent,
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
    Fuel(u32),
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
            _ if after.fuel_seconds > before.fuel_seconds
                && !matches!(contact, TableEvent::SkillShot(_)) =>
            {
                Some(Self::Fuel(after.fuel_seconds - before.fuel_seconds))
            }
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
            Self::Selected | Self::Kickback | Self::Fuel(_) => 1,
            _ => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum ReturnCue {
    Opening(Side),
    Rollback(Side),
    Gate(GateTarget),
    Pocket(Shot),
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Motion {
    pub aiming: Option<(Side, Aim)>,
    pub cue_ticks: u32,
    pub spinner_ticks: u32,
    pub shooter_gates: [f32; 2],
    pub tail: [(f32, f32); 6],
    pub heights: [f32; 6],
    pub contact_height: f32,
    pub flash: u8,
    pub points: u64,
    pub contact: (f32, f32),
    pub hit: Option<TableEvent>,
    pub skill_ticks: u32,
    pub notice: Option<Notice>,
    pub notice_ticks: u32,
    pub return_cue: Option<(ReturnCue, u32)>,
    pub nudge: Option<(Nudge, u32)>,
}

impl Motion {
    pub const DURATION: u32 = TICKS_PER_SECOND * 3 / 2;
    pub const CUE_PERIOD: u32 = TICKS_PER_SECOND * 3 / 2;
    pub const NUDGE_TICKS: u32 = TICKS_PER_SECOND / 2;
    const AIM_DISTANCE: f32 = 40.;
    const AIM_LINE: f32 = pinball_core::FLIPPER_Y - Self::AIM_DISTANCE;

    pub fn plunge(table: Table, strength: f32) -> Self {
        // Read the plunger stop once, before either hand moves to catch.
        // A partial stroke won't have a known return until the skill exit.
        let return_cue = (strength >= 1.).then(|| {
            let arm = table.launch_aim().unwrap_or(Side::Right);
            (ReturnCue::Opening(arm), 5 * TICKS_PER_SECOND)
        });
        Self {
            return_cue,
            ..Self::default()
        }
    }

    pub fn sample(&mut self, state: &Table, (previous, contact): (Status, Option<TableEvent>)) {
        self.cue_ticks = (self.cue_ticks + 1) % Self::CUE_PERIOD;
        self.heights.rotate_left(1);
        self.heights[5] = state.elevation();
        self.tail.rotate_left(1);
        self.tail[5] = state.position();
        let current = state.status();
        // Choose while stationary. A timer changing during the roll must
        // never move the mark the player is already aiming for.
        if !state.is_live()
            || current.tilted
            || (state.position().1 - pinball_core::FLIPPER_Y).abs() > Self::AIM_DISTANCE
        {
            self.aiming = None;
        } else if let Some(side) = self.cradle(*state) {
            self.aiming = Some((side, guidance::from_catch(side, current)));
        }
        self.follow_return(*state);
        self.follow_launcher(state);
        self.nudge = self
            .nudge
            .and_then(|(dir, left)| left.checked_sub(1).map(|n| (dir, n)));
        self.flash = self.flash.saturating_sub(1);
        self.spinner_ticks = self.spinner_ticks.saturating_sub(1);
        self.skill_ticks = self.skill_ticks.saturating_sub(1);
        self.notice_ticks = self.notice_ticks.saturating_sub(1);
        if self.notice_ticks == 0 {
            self.notice = None;
        }
        let Some(hit) = contact else { return };
        if let TableEvent::SkillShot(level) = hit {
            self.return_cue = Some((ReturnCue::Opening(level.return_side()), Self::DURATION));
        }
        if current.score <= previous.score || !state.is_live() {
            return;
        }
        // Coast independently of later contacts and higher priority
        // mission announcements, even if the tank was already full.
        if hit == TableEvent::Shot(Shot::LaunchRamp) {
            self.spinner_ticks = Self::DURATION;
        }
        if current.skill_shot != previous.skill_shot {
            self.skill_ticks = 2 * TICKS_PER_SECOND;
        }
        self.points = current.score - previous.score;
        self.flash = 48;
        self.contact = state.position();
        self.contact_height = state.elevation();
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

    // Swing each flap ahead of the ball. Let it close only once the
    // ball has cleared the sweep, even on a very slow exit.
    fn follow_launcher(&mut self, state: &Table) {
        let (x, y) = state.position();
        let [top, wall, _] = LAUNCH_RAIL;
        let approach = [top.0 + 18. - x, y - (SKILL_EXIT_Y - 24.)];
        let clear = [
            x < top.0 - 36. || y > top.1 + 38.,
            x < wall.0 - 42. || y > SKILL_EXIT_Y + 26.,
        ];
        for (i, gate) in self.shooter_gates.iter_mut().enumerate() {
            if state.skill_level().is_some() && approach[i] > 0. {
                *gate = (approach[i] / 12.).min(1.);
            } else if clear[i] || *gate < 1. {
                *gate = (*gate - 1. / 12.).max(0.);
            }
        }
    }

    // Keep the cue through the return. A scoop only holds the ball for
    // a fraction of a second and can send it to the opposite flipper.
    fn follow_return(&mut self, table: Table) {
        let [.., (_, from), (_, to)] = self.tail;
        if let Some(side) = table.rollback_side() {
            self.return_cue = Some((ReturnCue::Rollback(side), Self::DURATION));
            return;
        }
        self.return_cue = match table.active_shot() {
            Some(Shot::LaunchRamp | Shot::Orbit | Shot::Hyperspace) => table
                .upcoming_gate()
                .filter(|gate| gate.open)
                .map(|gate| (ReturnCue::Gate(gate.target), 5 * TICKS_PER_SECOND)),
            Some(Shot::BlackHole) => Some((ReturnCue::Pocket(Shot::BlackHole), Self::DURATION)),
            Some(_) => table
                .pocket_exit()
                .map(|pocket| (ReturnCue::Pocket(pocket), Self::DURATION)),
            // An on-the-fly shot skips the catch. Retire the old hint
            // when the ball actually leaves the flippers going upfield.
            None if from >= Self::AIM_LINE
                && to < Self::AIM_LINE
                && table.position().0 < pinball_core::FIELD_WIDTH =>
            {
                None
            }
            None if self.nudge.is_some() => None,
            None => self.return_cue.and_then(|(cue, left)| {
                (table.is_live() && !table.recovering() && self.cradle(table).is_none())
                    .then_some((cue, left.checked_sub(1)?))
            }),
        };
    }

    /// A slow ball at the hinge with the bat raised is ready to aim.
    pub fn cradle(self, table: Table) -> Option<Side> {
        let (x, y) = table.position();
        if !table.is_live()
            || table.status().tilted
            || y < Self::AIM_LINE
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
