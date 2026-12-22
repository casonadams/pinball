#[cfg(target_arch = "wasm32")]
mod browser;
mod synth;

use crate::feedback::Notice;
#[cfg(target_arch = "wasm32")]
use browser::player;
use std::cell::Cell;
use synth::Cue;

use nsh_core::prelude::*;
use pinball_core::{MissionStatus, Shot, Side, TableEvent};

use super::{play::Play, records::Records};

#[derive(Clone, Copy)]
pub(super) struct Audio {
    records: Records,
    unavailable: Signal<bool>,
    blocked: Signal<bool>,
    pub(super) clips: Signal<bool>,
    #[cfg(target_arch = "wasm32")]
    retry: Stored<std::rc::Rc<Cell<bool>>>,
}

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    live: bool,
    saved: bool,
    mission: MissionStatus,
    tilted: bool,
    nudges: u8,
    score: u64,
    raised: [bool; 2],
    notice: Option<Notice>,
    hit: Option<TableEvent>,
    attack: u8,
}

impl Snapshot {
    fn capture(play: Play) -> Self {
        let table = play.table.get();
        let status = table.status();
        let motion = play.motion.get();
        Self {
            live: table.is_live(),
            saved: status.ball_return.is_some(),
            mission: status.mission,
            tilted: status.tilted,
            nudges: status.nudges,
            score: status.score,
            raised: [Side::Left, Side::Right].map(|s| play.flipper_held(s)),
            notice: motion.notice,
            hit: motion.hit,
            attack: status.attack_level,
        }
    }

    fn change(self, old: Self) -> Option<Cue> {
        match (self.live, old.live) {
            (true, false) => Some(Cue::Launch),
            (false, true) => Some(if self.saved { Cue::Save } else { Cue::Drain }),
            _ if self.tilted && !old.tilted => Some(Cue::Tilt),
            _ if self.nudges > old.nudges => Some(Cue::Nudge),
            _ if self.live && self.score > old.score => Some(self.score_cue(old)),
            _ if !self.tilted
                && self
                    .raised
                    .iter()
                    .zip(old.raised)
                    .any(|(&now, was)| now && !was) =>
            {
                Some(Cue::Flip)
            }
            _ => None,
        }
    }

    fn score_cue(self, old: Self) -> Cue {
        if self.notice != old.notice
            && let Some(n) = self.notice
        {
            if matches!(n, Notice::Fuel(_)) && self.hit == Some(TableEvent::Shot(Shot::LaunchRamp))
            {
                return Cue::Ramp;
            }
            return notice_cue(n);
        }
        if matches!(self.mission, MissionStatus::Active { .. })
            && self.mission != old.mission
            && !matches!(self.hit, Some(TableEvent::Shot(_)))
        {
            return Cue::Goal;
        }
        match self.hit {
            Some(TableEvent::SkillShot(_)) => Cue::Skill,
            Some(TableEvent::Shot(Shot::LaunchRamp)) => Cue::Ramp,
            Some(TableEvent::Shot(Shot::Orbit)) => Cue::Orbit,
            Some(TableEvent::Shot(Shot::Hyperspace)) => Cue::Hyper,
            Some(TableEvent::Shot(_)) => Cue::Pocket,
            Some(
                TableEvent::Lane(_)
                | TableEvent::Reentry(_)
                | TableEvent::SpaceWarp
                | TableEvent::Refuel(_),
            ) => Cue::Lane,
            Some(TableEvent::Spinner(_)) => Cue::Spinner,
            Some(TableEvent::Slingshot) => Cue::Sling,
            Some(TableEvent::Target(_)) => Cue::Target,
            _ => Cue::Bumper,
        }
    }

    fn pitch(self, cue: Cue) -> f32 {
        match cue {
            Cue::Bumper => 1. + f32::from(self.attack) * 0.15,
            Cue::Goal => match self.mission {
                MissionStatus::Active { remaining, .. } => {
                    1. + f32::from(8 - remaining.min(8)) * 0.045
                }
                _ => 1.,
            },
            Cue::Flip if self.raised[1] => 1.09,
            _ => 1.,
        }
    }
}

fn notice_cue(notice: Notice) -> Cue {
    match notice {
        Notice::Selected => Cue::Ready,
        Notice::Started | Notice::Stage => Cue::Start,
        Notice::Attack(_) | Notice::Launch(_) => Cue::Bank,
        Notice::Multiplier(_) => Cue::Multiplier,
        Notice::Combo => Cue::Combo,
        Notice::Jackpot(_) => Cue::Jackpot,
        Notice::Complete(_) => Cue::Win,
        Notice::Promoted(_) => Cue::Promotion,
        Notice::Kickback => Cue::Save,
        _ => Cue::Reward,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn player(audio: Audio) -> impl Fn(Cue, f32) {
    use std::{cell::RefCell, rc::Rc};
    let sounds = Rc::new(RefCell::new(Vec::new()));
    let loaded = Rc::clone(&sounds);
    spawn(async move {
        for cue in Cue::ALL {
            match load_sound(cue.wave()).await {
                Ok(clip) => loaded.borrow_mut().push((cue, clip)),
                Err(_) => {
                    audio.unavailable.set(true);
                    break;
                }
            }
        }
    });
    move |cue, pitch| {
        if let Some((_, clip)) = sounds.borrow().iter().find(|(kind, _)| *kind == cue) {
            clip.play(cue.volume(), pitch);
        }
    }
}

impl Audio {
    pub(super) fn new(play: Play, records: Records) -> Self {
        let audio = Self {
            records,
            unavailable: signal(false),
            blocked: signal(false),
            clips: signal(false),
            #[cfg(target_arch = "wasm32")]
            retry: stored(std::rc::Rc::new(Cell::new(false))),
        };
        let play_cue = player(audio);
        let current = computed(move || Snapshot::capture(play));
        let previous = Cell::new(None);
        effect(move || {
            let next = current.get();
            let muted = audio.muted() || audio.blocked();
            let Some((old, was_muted)) = previous.replace(Some((next, muted))) else {
                return;
            };
            if muted || audio.unavailable() {
                return;
            }
            if was_muted {
                play_cue(Cue::Lane, 1.);
            } else if let Some(cue) = next.change(old) {
                play_cue(cue, next.pitch(cue));
            }
        });
        audio
    }

    pub(super) fn muted(self) -> bool {
        self.records.muted()
    }

    pub(super) fn unavailable(self) -> bool {
        self.unavailable.get()
    }

    pub(super) fn blocked(self) -> bool {
        self.blocked.get()
    }

    pub(super) fn can_choose_clips(self) -> bool {
        #[cfg(target_arch = "wasm32")]
        return browser::can_choose_clips();
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    pub(super) fn toggle(self) {
        // A native release can restore sound before NSH receives the
        // button press. Never interpret that same retry as a mute.
        #[cfg(target_arch = "wasm32")]
        if self.retry.with(|retry| retry.replace(false)) {
            return;
        }
        if !self.blocked() || self.muted() {
            self.records.toggle_sound();
        }
    }
}
