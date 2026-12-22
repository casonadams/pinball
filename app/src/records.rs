use nsh_core::{prelude::*, storage::Storage};
use pinball_core::BallStatus;

use super::play::Play;

const KEY: &str = "pinball.records.v1";
pub(super) const DEFAULT_KEYS: [char; 6] = ['z', '/', ' ', 'x', '.', '^'];
pub(super) const ACTIONS: [&str; 6] = [
    "Left flipper",
    "Right flipper",
    "Launch",
    "Nudge left",
    "Nudge right",
    "Nudge up",
];

#[derive(Clone, PartialEq)]
struct Saved {
    muted: bool,
    keys: [char; 6],
    scores: Vec<u64>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            muted: false,
            keys: DEFAULT_KEYS,
            scores: Vec::new(),
        }
    }
}

impl Saved {
    fn decode(raw: &str) -> Option<Self> {
        // No valid v1 record can exceed ten u64 scores and six ASCII keys.
        if raw.len() > 220 {
            return None;
        }
        let (muted, rest) = raw.split_once('|')?;
        let muted = match muted {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let (keys, rest) = rest.split_once('|')?;
        let keys: [char; 6] = keys.chars().collect::<Vec<_>>().try_into().ok()?;
        if keys
            .iter()
            .enumerate()
            .any(|(i, &key)| !valid_key(key) || keys[..i].contains(&key))
        {
            return None;
        }
        let mut scores = Vec::new();
        if !rest.is_empty() {
            for part in rest.split(',') {
                if scores.len() == 10 {
                    return None;
                }
                scores.push(part.parse::<u64>().ok()?);
            }
        }
        scores.sort_unstable_by(|a, b| b.cmp(a));
        Some(Self {
            muted,
            keys,
            scores,
        })
    }

    fn encode(&self) -> String {
        let keys: String = self.keys.iter().collect();
        let scores = self
            .scores
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        format!("{}|{keys}|{scores}", u8::from(self.muted))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Section {
    Guide,
    Shots,
    Scores,
    Keys,
}

#[derive(Clone, Copy)]
pub(super) struct Records {
    saved: Signal<Saved>,
    can_persist: bool,
    pub(super) section: Signal<Option<Section>>,
    pub(super) editing: Signal<Option<usize>>,
    warning: Signal<&'static str>,
    conflict: Signal<bool>,
}

impl Records {
    pub(super) fn new(play: Play) -> Self {
        let raw = Storage::get_item(KEY);
        let restored = raw.as_deref().and_then(Saved::decode);
        let can_persist = raw.is_some() || storage_round_trip();
        let warning = if raw.is_some() && restored.is_none() {
            "Stored records were unreadable. Using defaults."
        } else if !can_persist {
            "Storage unavailable. Changes last until reload."
        } else {
            ""
        };
        let records = Self {
            saved: signal(restored.unwrap_or_default()),
            can_persist,
            section: signal(None),
            editing: signal(None),
            warning: signal(warning),
            conflict: signal(false),
        };
        let over = computed(move || play.game_over());
        effect(move || {
            if over.get() {
                untracked(|| {
                    let status = play.table.get().status();
                    if status.ball == BallStatus::GameOver {
                        records.change(|saved| {
                            let index =
                                saved.scores.partition_point(|&score| score >= status.score);
                            if index < 10 {
                                saved.scores.insert(index, status.score);
                                saved.scores.truncate(10);
                            }
                        });
                    }
                });
            }
        });
        records
    }

    pub(super) fn muted(self) -> bool {
        self.saved.with(|saved| saved.muted)
    }

    pub(super) fn toggle_sound(self) {
        self.change(|saved| saved.muted = !saved.muted);
    }

    pub(super) fn keys(self) -> [char; 6] {
        self.saved.with(|saved| saved.keys)
    }

    pub(super) fn warning(self) -> &'static str {
        self.warning.get()
    }

    pub(super) fn scores(self) -> Vec<u64> {
        self.saved.with(|saved| saved.scores.clone())
    }

    pub(super) fn best(self) -> u64 {
        self.saved
            .with(|saved| saved.scores.first().copied().unwrap_or(0))
    }

    pub(super) fn conflict(self) -> bool {
        self.conflict.get()
    }

    pub(super) fn edit(self, index: Option<usize>) {
        self.editing.set(index);
        self.conflict.set(false);
    }

    pub(super) fn reset_keys(self) {
        self.change(|saved| saved.keys = DEFAULT_KEYS);
        self.edit(None);
    }

    pub(super) fn show(self, section: Section) {
        self.edit(None);
        self.section.set(Some(section));
    }

    pub(super) fn close(self) {
        self.editing.set(None);
        self.conflict.set(false);
        self.section.set(None);
    }

    pub(super) fn rebind(self, index: usize, key: char) {
        if self
            .keys()
            .iter()
            .enumerate()
            .any(|(i, &used)| i != index && used == key)
        {
            self.conflict.set(true);
        } else {
            self.change(|saved| saved.keys[index] = key);
            self.editing.set(None);
            self.conflict.set(false);
        }
    }

    fn change(self, apply: impl FnOnce(&mut Saved)) {
        self.saved.update(apply);
        // A blocked read can look just like a new profile. Do not overwrite
        // unseen records with defaults, even if writes are still allowed.
        if !self.can_persist {
            return;
        }
        let raw = self.saved.with(Saved::encode);
        self.warning.set(if Storage::set_item(KEY, raw).is_ok() {
            ""
        } else {
            "Could not save records or preferences."
        });
    }
}

pub(super) fn valid_key(key: char) -> bool {
    key.is_ascii_lowercase() || key.is_ascii_digit() || matches!(key, '/' | '.' | ' ' | '^')
}

pub(super) fn key_name(key: char) -> String {
    match key {
        ' ' => "Space".to_owned(),
        '^' => "Up".to_owned(),
        _ => key.to_ascii_uppercase().to_string(),
    }
}

const PROBE: &str = "pinball.storage-check";

fn storage_round_trip() -> bool {
    if Storage::set_item(PROBE, "1").is_err() {
        return false;
    }
    let readable = can_read_probe();
    Storage::remove_item(PROBE);
    readable
}

#[cfg(target_arch = "wasm32")]
fn can_read_probe() -> bool {
    // NSH reads from a cache. Verify a first visit against the actual
    // browser backend, including the case where loading the cache failed.
    let prefix = "nsh:io.github.casonadams.pinball:";
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .is_some_and(|storage| {
            matches!(storage.get_item(&format!("{prefix}{KEY}")), Ok(None))
                && matches!(storage.get_item(&format!("{prefix}{PROBE}")), Ok(Some(value)) if value == "1")
        })
}

#[cfg(not(target_arch = "wasm32"))]
fn can_read_probe() -> bool {
    Storage::get_item(PROBE).as_deref() == Some("1")
}
