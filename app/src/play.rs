use std::{cell::Cell, time::Duration};

use nsh_core::{platform::Lifecycle, prelude::*, time::Instant};
use pinball_core::{BallStatus, FrameClock, Nudge, Side, Status, TICKS_PER_SECOND, Table};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Flip(Side),
    Launch,
    Nudge(Nudge),
    Pause,
}

#[derive(PartialEq)]
pub(super) enum Source {
    Key(SharedString),
    Touch(u32),
}

#[derive(Clone, Copy)]
pub(super) struct Release<'a> {
    pub(super) source: &'a Source,
    pub(super) canceled: bool,
}

#[derive(Clone, Default, PartialEq)]
struct Hold {
    key: Option<SharedString>,
    touch: Option<u32>,
}

impl Hold {
    fn active(&self) -> bool {
        self.key.is_some() || self.touch.is_some()
    }

    fn press(&mut self, source: Source) {
        match source {
            Source::Key(key) if self.key.is_none() => self.key = Some(key),
            Source::Touch(id) if self.touch.is_none() => self.touch = Some(id),
            _ => {}
        }
    }

    fn release(&mut self, source: &Source) {
        match source {
            Source::Key(key) if self.key.as_ref() == Some(key) => self.key = None,
            Source::Touch(id) if self.touch == Some(*id) => self.touch = None,
            _ => {}
        }
    }
}

#[derive(PartialEq)]
struct Charge {
    source: Source,
    started: Instant,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Motion {
    pub(super) tail: [(f32, f32); 6],
    pub(super) flash: u8,
    pub(super) points: u64,
    pub(super) contact: (f32, f32),
    pub(super) skill_ticks: u32,
}

impl Motion {
    fn sample(&mut self, state: &Table, previous: Status) {
        let current = state.status();
        self.tail.rotate_left(1);
        self.tail[5] = state.position();
        self.flash = self.flash.saturating_sub(1);
        self.skill_ticks = self.skill_ticks.saturating_sub(1);
        if current.skill_shot != previous.skill_shot {
            self.skill_ticks = 2 * TICKS_PER_SECOND;
        }
        if current.score > previous.score {
            self.points = current.score - previous.score;
            self.flash = 48;
            self.contact = state.position();
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Play {
    pub(super) motion: Signal<Motion>,
    pub(super) table: Signal<Table>,
    paused: Signal<bool>,
    flippers: Signal<[Hold; 2]>,
    charge: Signal<Option<Charge>>,
    charge_percent: Signal<u32>,
}

impl Play {
    pub(super) fn new() -> Self {
        let play = Self {
            table: signal(Table::default()),
            motion: signal(Motion::default()),
            paused: signal(false),
            flippers: signal([Hold::default(), Hold::default()]),
            charge: signal(None),
            charge_percent: signal(0),
        };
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
        self.charge_started().map(|_| self.charge_percent.get())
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

    pub(super) fn release(self, action: Action, release: Release<'_>) {
        match action {
            Action::Flip(side) => self.change_flipper(side, |hold| hold.release(release.source)),
            Action::Launch => self.release_charge(release),
            Action::Nudge(_) | Action::Pause => {}
        }
    }

    pub(super) fn nudge(self, direction: Nudge) {
        if !self.paused() {
            self.table.update(|table| table.nudge(direction));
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
                self.motion.set(Motion::default());
                self.table
                    .update(|table| table.launch(charge_strength(started)));
            }
        }
    }

    fn watch_charge(self) {
        effect(move || {
            self.charge_percent.set(0);
            if let Some(started) = self.charge_started() {
                let task = spawn(async move {
                    loop {
                        let percent = (charge_strength(started) * 100.0) as u32;
                        self.charge_percent.set(percent);
                        if percent == 100 {
                            break;
                        }
                        timer(Duration::from_millis(32)).await;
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
                let task = spawn(tick_table(self));
                cleanup(move || task.cancel());
            }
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

async fn tick_table(play: Play) {
    let table = play.table;
    let mut motion = play.motion.get();
    let mut last = Instant::now();
    let mut clock = FrameClock::default();
    while table.get().is_live() {
        // Wake on the display boundary so a press does not wait for a
        // separate timer and then another frame for its first painted stroke.
        // FrameClock still owns the fixed 120 Hz simulation cadence.
        next_frame().await;
        let now = Instant::now();
        let ticks = clock.advance(now - last);
        last = now;
        if ticks != 0 {
            table.update(|state| {
                for _ in 0..ticks {
                    if !state.is_live() {
                        break;
                    }
                    let previous = state.status();
                    state.tick();
                    motion.sample(state, previous);
                }
            });
            play.motion.set(motion);
        }
    }
}
