#[cfg(target_arch = "wasm32")]
mod pointers;

use crate::feedback::Motion;
use std::cell::Cell;

use nsh_core::{platform::Lifecycle, prelude::*, time::Instant};
use pinball_core::{BallStatus, FrameClock, Nudge, Side, Table};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Flip(Side),
    Launch,
    Nudge(Nudge),
    Pause,
}

#[derive(Clone, PartialEq)]
pub(super) enum Source {
    Key(SharedString),
    Touch {
        id: u32,
        target: u32,
    },
    #[cfg(target_arch = "wasm32")]
    Finger(i32),
    #[cfg(target_arch = "wasm32")]
    Pad(Action),
    Activation,
}

impl Source {
    // The target stays fixed from press to release, even after sliding
    // off a pad. Signed browser IDs can share the host's unsigned zero.
    pub(super) fn touch(point: &nsh_core::TouchPoint) -> Self {
        Self::Touch {
            id: point.id,
            target: point.target,
        }
    }
}

pub(super) const PAD_ACTIONS: [(&str, Action); 3] = [
    ("left-flipper", Action::Flip(Side::Left)),
    ("right-flipper", Action::Flip(Side::Right)),
    ("launcher", Action::Launch),
];

#[derive(Clone, Copy)]
pub(super) struct Release<'a> {
    pub(super) source: &'a Source,
    pub(super) canceled: bool,
}

#[derive(Clone, Default, PartialEq)]
struct Hold(Vec<Source>);

impl Hold {
    fn active(&self) -> bool {
        !self.0.is_empty()
    }

    fn press(&mut self, source: Source) {
        if !self.0.contains(&source) {
            self.0.push(source);
        }
    }

    fn release(&mut self, source: &Source) {
        self.0.retain(|owner| owner != source);
    }
}

#[derive(PartialEq)]
struct Charge {
    source: Source,
    started: Instant,
}

struct Timeline {
    last: Instant,
    clock: FrameClock,
}

#[derive(Clone, Copy)]
pub(super) struct Play {
    pub(super) motion: Signal<Motion>,
    pub(super) table: Signal<Table>,
    paused: Signal<bool>,
    flippers: Signal<[Hold; 2]>,
    charge: Signal<Option<Charge>>,
    pull: Signal<f32>,
    timeline: Stored<Option<Timeline>>,
}

impl Play {
    pub(super) fn new() -> Self {
        let play = Self {
            table: signal(Table::default()),
            motion: signal(Motion::default()),
            paused: signal(false),
            flippers: signal([Hold::default(), Hold::default()]),
            charge: signal(None),
            pull: signal(0.),
            timeline: stored(None),
        };
        #[cfg(target_arch = "wasm32")]
        pointers::watch(play);
        play.watch_lifecycle();
        play.watch_charge();
        play.drive_table();
        play
    }

    pub(super) fn paused(self) -> bool {
        self.paused.get()
    }

    pub(super) fn flipper_held(self, side: Side) -> bool {
        self.flippers
            .with(|holds| holds[flipper_index(side)].active())
    }

    pub(super) fn charge_percent(self) -> Option<u32> {
        self.pull().map(|pull| (pull * 100.) as u32)
    }

    pub(super) fn pull(self) -> Option<f32> {
        self.charge_started().map(|_| self.pull.get())
    }

    fn charge_started(self) -> Option<Instant> {
        self.charge
            .with(|charge| charge.as_ref().map(|charge| charge.started))
    }

    pub(super) fn pause(self) {
        self.paused.set(true);
        self.flippers.set([Hold::default(), Hold::default()]);
        self.charge.set(None);
        self.table.update(Table::release_flippers);
    }

    pub(super) fn game_over(self) -> bool {
        self.table.get().status().ball == BallStatus::GameOver
    }

    pub(super) fn restart(self) {
        self.pause();
        self.motion.set(Motion::default());
        self.table.set(Table::default());
        self.paused.set(false);
    }

    pub(super) fn toggle_pause(self) {
        if self.paused() {
            self.paused.set(false);
        } else {
            self.pause();
        }
    }

    pub(super) fn press(self, action: Action, source: Source) {
        if matches!(action, Action::Pause) {
            self.toggle_pause();
        } else if !self.paused() {
            match action {
                Action::Flip(side) => self.change_flipper(side, |hold| hold.press(source)),
                Action::Launch
                    if matches!(self.table.get().status().ball, BallStatus::Ready(_))
                        && self.charge_started().is_none() =>
                {
                    self.charge.set(Some(Charge {
                        source,
                        started: Instant::now(),
                    }));
                }
                Action::Nudge(direction) => self.nudge(direction),
                Action::Launch | Action::Pause => {}
            }
        }
    }

    // A normal pointer has already pressed the pad before the host
    // reports a button down. Give each pad a fallback only if needed.
    pub(super) fn button_down(self, action: Action) {
        if let Action::Flip(side) = action
            && self.flippers.with(|holds| {
                holds[flipper_index(side)]
                    .0
                    .iter()
                    .any(|s| !matches!(s, Source::Key(_)))
            })
        {
            return;
        }
        self.press(action, Source::Activation);
    }

    pub(super) fn button_up(self, action: Action) {
        match action {
            Action::Flip(side) => {
                if self
                    .flippers
                    .with(|holds| holds[flipper_index(side)].0.contains(&Source::Activation))
                {
                    self.change_flipper(side, |hold| hold.release(&Source::Activation));
                }
            }
            Action::Launch => {
                let Some(started) = self.button_charge() else {
                    return;
                };
                // Press-up also fires on cancel. Only a completed press
                // will call activate_launcher before the next frame.
                spawn(async move {
                    next_frame().await;
                    if self.button_charge() == Some(started) {
                        self.charge.set(None);
                    }
                });
            }
            Action::Nudge(_) | Action::Pause => {}
        }
    }

    fn button_charge(self) -> Option<Instant> {
        self.charge.with(|charge| {
            charge
                .as_ref()
                .filter(|c| c.source == Source::Activation)
                .map(|c| c.started)
        })
    }

    pub(super) fn activate_launcher(self, without_pointer: bool) {
        if without_pointer {
            self.press(Action::Launch, Source::Activation);
        }
        self.release_charge(Release {
            source: &Source::Activation,
            canceled: false,
        });
    }

    // A source owns its press even if the pad has moved, been replaced
    // by a resize, or another pad is receiving the last event of the gesture.
    pub(super) fn release(self, release: Release<'_>) {
        for side in [Side::Left, Side::Right] {
            self.change_flipper(side, |hold| hold.release(release.source));
        }
        self.release_charge(release);
    }

    fn nudge(self, direction: Nudge) {
        self.advance();
        // Only the table knows whether the ball can move on this tap.
        let previous = self.table.get_untracked().status().nudges;
        self.table.update(|table| table.nudge(direction));
        let status = self.table.get_untracked().status();
        if status.nudges > previous && !status.tilted {
            self.motion
                .update(|motion| motion.nudge = Some((direction, Motion::NUDGE_TICKS)));
        }
    }

    fn change_flipper(self, side: Side, change: impl FnOnce(&mut Hold)) {
        let mut changed = None;
        self.flippers.update(|holds| {
            let hold = &mut holds[flipper_index(side)];
            let before = hold.active();
            change(hold);
            let active = hold.active();
            if before != active {
                changed = Some(active);
            }
        });
        if let Some(active) = changed {
            // A press between paints must not change the part of the
            // roll that happened before the player's finger landed.
            self.advance();
            self.table.update(|table| table.set_flipper(side, active));
        }
    }

    fn release_charge(self, release: Release<'_>) {
        let started = self.charge.with(|charge| {
            charge
                .as_ref()
                .filter(|charge| charge.source == *release.source)
                .map(|charge| charge.started)
        });
        if let Some(started) = started {
            self.charge.set(None);
            if !release.canceled && !self.paused() {
                let strength = charge_strength(started);
                self.motion
                    .set(Motion::plunge(self.table.get_untracked(), strength));
                self.table.update(|table| table.launch(strength));
            }
        }
    }

    fn watch_charge(self) {
        effect(move || {
            self.pull.set(0.);
            if let Some(started) = self.charge_started() {
                let task = spawn(async move {
                    loop {
                        let strength = charge_strength(started);
                        self.pull.set(strength);
                        if strength >= 1.0 {
                            break;
                        }
                        next_frame().await;
                    }
                });
                cleanup(move || task.cancel());
            }
        });
    }

    fn watch_lifecycle(self) {
        let was_active = Cell::new(false);
        effect(move || {
            let active = lifecycle() == Lifecycle::Active;
            if was_active.replace(active) && !active {
                self.pause();
            }
        });
    }

    fn drive_table(self) {
        let live = computed(move || self.table.get().is_live());
        effect(move || {
            if !self.paused() && live.get() {
                self.timeline.with(|timeline| {
                    *timeline = Some(Timeline {
                        last: Instant::now(),
                        clock: FrameClock::default(),
                    });
                });
                let task = spawn(async move {
                    while self.table.get_untracked().is_live() {
                        next_frame().await;
                        self.advance();
                    }
                });
                cleanup(move || {
                    task.cancel();
                    self.timeline.with(|timeline| *timeline = None);
                });
            }
        });
    }

    fn advance(self) {
        // Inputs and paints share one fractional 120 Hz clock. Finish
        // borrowing it before a drain can stop the animation task.
        let ticks = self.timeline.with(|timeline| {
            let Some(timeline) = timeline else { return 0 };
            let now = Instant::now();
            let ticks = timeline.clock.advance(now - timeline.last);
            timeline.last = now;
            ticks
        });
        if ticks == 0 {
            return;
        }
        let mut motion = self.motion.get_untracked();
        // A score change and its contact reach the HUD and sound together.
        batch(|| {
            self.table.update(|state| {
                for _ in 0..ticks {
                    if !state.is_live() {
                        break;
                    }
                    let previous = state.status();
                    let hit = state.tick();
                    motion.sample(state, (previous, hit));
                }
            });
            self.motion.set(motion);
        });
    }
}

fn flipper_index(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}

fn charge_strength(start: Instant) -> f32 {
    (start.elapsed().as_secs_f32() / 0.85).min(1.0)
}
