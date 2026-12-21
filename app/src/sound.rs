use std::{
    cell::{Cell, RefCell},
    f32::consts::TAU,
    rc::Rc,
};

use nsh_core::prelude::*;
use pinball_core::{MissionStatus, Shot, Side};

use super::{play::Play, records::Records};

#[derive(Clone, Copy)]
pub(super) struct Audio {
    records: Records,
    unavailable: Signal<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum Cue {
    Launch,
    Impact,
    Flip,
    Ramp,
    Win,
    Tilt,
    Drain,
}

#[derive(Clone, Copy, PartialEq)]
struct Snapshot {
    live: bool,
    shot: Option<Shot>,
    mission: MissionStatus,
    tilted: bool,
    score: u64,
    raised: [bool; 2],
}

impl Snapshot {
    fn capture(play: Play) -> Self {
        let table = play.table.get();
        let status = table.status();
        Self {
            live: table.is_live(),
            shot: table.active_shot(),
            mission: status.mission,
            tilted: status.tilted,
            score: status.score,
            raised: [Side::Left, Side::Right].map(|s| play.flipper_held(s)),
        }
    }

    fn change(self, old: Self) -> Option<Cue> {
        match (self.live, old.live) {
            (true, false) => Some(Cue::Launch),
            (false, true) => Some(Cue::Drain),
            _ if self.tilted && !old.tilted => Some(Cue::Tilt),
            _ if self.mission != old.mission
                && matches!(self.mission, MissionStatus::Complete { .. }) =>
            {
                Some(Cue::Win)
            }
            _ if self.shot.is_some() && self.shot != old.shot => Some(Cue::Ramp),
            _ if self.live && self.score > old.score => Some(Cue::Impact),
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
}

impl Audio {
    pub(super) fn new(play: Play, records: Records) -> Self {
        let audio = Self {
            records,
            unavailable: signal(false),
        };
        let sounds = Rc::new(RefCell::new(Vec::new()));
        let loaded = Rc::clone(&sounds);
        spawn(async move {
            for cue in [
                Cue::Launch,
                Cue::Impact,
                Cue::Flip,
                Cue::Ramp,
                Cue::Win,
                Cue::Tilt,
                Cue::Drain,
            ] {
                match load_sound(wave(cue)).await {
                    Ok(clip) => loaded.borrow_mut().push((cue, clip)),
                    Err(_) => {
                        audio.unavailable.set(true);
                        break;
                    }
                }
            }
        });
        let current = computed(move || Snapshot::capture(play));
        let previous = Cell::new(None);
        effect(move || {
            let next = current.get();
            let Some(old) = previous.replace(Some(next)) else {
                return;
            };
            let Some(cue) = next.change(old) else {
                return;
            };
            if !untracked(|| audio.muted() || audio.unavailable())
                && let Some((_, clip)) = sounds.borrow().iter().find(|(kind, _)| *kind == cue)
            {
                let volume = match cue {
                    Cue::Flip => 0.22,
                    Cue::Impact => 0.29,
                    _ => 0.52,
                };
                clip.play(volume, 1.);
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

    pub(super) fn toggle(self) {
        self.records.toggle_sound();
    }
}

// Each note is an independent chirp, given by start and end Hz. The short
// attack and decaying envelope keep the ends silent, even between notes.
fn voice(cue: Cue) -> (u32, &'static [(f32, f32)]) {
    match cue {
        Cue::Launch => (150, &[(115., 600.)]),
        Cue::Impact => (90, &[(1020., 820.)]),
        Cue::Flip => (45, &[(240., 55.)]),
        Cue::Ramp => (86, &[(395., 525.), (525., 790.)]),
        Cue::Win => (
            121,
            &[(523., 523.), (659., 659.), (784., 784.), (1047., 1047.)],
        ),
        Cue::Tilt => (190, &[(165., 90.), (123., 75.)]),
        Cue::Drain => (127, &[(392., 329.), (294., 196.), (196., 110.)]),
    }
}

fn wave(cue: Cue) -> Vec<u8> {
    const RATE: u32 = 24_000;
    let (millis, notes) = voice(cue);
    let samples = millis * (RATE / 1000);
    let bytes = samples * notes.len() as u32 * 2;
    let mut wav = Vec::with_capacity((44 + bytes) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(b"\x02\0\x10\0data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    for &(start, end) in notes {
        for i in 0..samples {
            let t = i as f32 / samples as f32;
            let angle = TAU * (i as f32 / RATE as f32) * (start + (end - start) * t * 0.5);
            let envelope = (i as f32 / 48.).min(1.) * (1. - t).powi(2);
            let sample =
                (angle.sin() + 0.2 * (angle * 2.01).sin() + 0.12 * (angle * 3.).sin()) * envelope;
            wav.extend_from_slice(&((sample * 19_000.) as i16).to_le_bytes());
        }
    }
    wav
}
