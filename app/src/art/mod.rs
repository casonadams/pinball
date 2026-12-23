mod aim;
mod cabinet;
mod coach;
mod cosmos;
mod cues;
mod effects;
mod fixtures;
mod ink;
mod inserts;
mod live;
mod lower;
mod mission;
mod rails;
mod shooter;
mod spinner;
mod symbols;
pub(super) use aim::shot_map;
pub use symbols::{Icon, balls, icon, logo};

use nsh_core::prelude::*;
use pinball_core::{
    Combo, FIXTURES, HyperspaceAward, Rank, SENSORS, SHOT_PATHS, Shot, Table, TableEvent,
};

use crate::play::Play;
use ink::{Ink, Pos};

const FRAME: Pos = (pinball_core::WIDTH + 64., pinball_core::HEIGHT + 24.);
const FOCUS: Pos = (pinball_core::WIDTH * 0.5, pinball_core::HEIGHT * 0.5 + 5.);
pub const ASPECT: f32 = FRAME.0 / FRAME.1;

#[derive(Default, Clone, Copy, PartialEq)]
struct Lights {
    mission: Option<mission::Display>,
    lit: u64,
    down: u64,
    fixtures: u64,
    sensors: u32,
    paths: u8,
    attack: u8,
    launch: u8,
    lanes: u32,
    rank: Rank,
    cells: u8,
    combo: u8,
    combo_seconds: u32,
    ladder: HyperspaceAward,
    hyper_value: u64,
    multiplier: u64,
    extra: bool,
    ramp: bool,
    hyper: bool,
    destination: Option<Shot>,
    riding: Option<Shot>,
    refuel: bool,
}

impl Lights {
    fn from_table(table: Table) -> Self {
        let s = table.status();
        let mut result = Self {
            mission: Some(mission::Display::new(s)),
            attack: s.attack_level,
            launch: s.launch_level,
            rank: s.rank,
            cells: s.rank_cells,
            combo_seconds: s.combo.seconds,
            ladder: s.next_hyperspace,
            hyper_value: s.hyperspace_points(),
            multiplier: s.multiplier,
            extra: s.extra_ball_lit,
            ramp: s.ramp_reflex_lit,
            hyper: s.hyperspace_reflex_lit,
            destination: s.wormhole_destination,
            riding: table.active_shot(),
            refuel: crate::guidance::aim_at_spinner(s),
            ..Self::default()
        };
        for (i, f) in FIXTURES.iter().enumerate() {
            let Some(event) = f.kind.event() else {
                continue;
            };
            if let TableEvent::Target(t) = event {
                result.lit |= u64::from(table.target_lit(t)) << i;
                result.down |= u64::from(s.target_down(t)) << i;
            }
            result.fixtures |= u64::from(table.guides(event)) << i;
        }
        for (i, sensor) in SENSORS.iter().enumerate() {
            result.lanes |= u32::from(s.lane_lit(sensor.event)) << i;
            result.sensors |= u32::from(table.guides(sensor.event)) << i;
        }
        for shot in Combo::ROUTES {
            result.combo |= u8::from(s.combo.includes(shot)) << (shot as u8);
        }
        for path in SHOT_PATHS {
            result.paths |= u8::from(s.guides_shot(path.shot)) << (path.shot as u8);
        }
        if result.refuel {
            result.paths = 1 << Shot::LaunchRamp as u8;
            result.fixtures = 0;
            result.sensors = 0;
        }
        result
    }
}

fn table_scale((w, h): Pos) -> f32 {
    (w / FRAME.0).min(h / FRAME.1)
}

pub(super) fn table_size(area: Pos) -> Pos {
    let scale = table_scale(area);
    (FRAME.0 * scale, FRAME.1 * scale)
}

// The ball and the straight part of the shooter lane are also a launch
// control until the ball is in play. Keep the target usable on small phones.
pub(super) fn on_launcher((w, h): Pos, at: Point<Points>) -> bool {
    let scale = table_scale((w, h));
    let right = w / 2. + FRAME.0 * scale / 2.;
    let top = h / 2. + (pinball_core::LAUNCH_BEND.1 - FOCUS.1) * scale;
    let bottom = h / 2. + FRAME.1 * scale / 2.;
    let left = w / 2. + (ink::screen(pinball_core::LAUNCH_RAIL[1]).0 - FOCUS.0) * scale;
    scale > 0.
        && (left.min(right - 44.)..=right).contains(&at.x.0)
        && (top..=bottom).contains(&at.y.0)
}

fn stage((w, h): Pos) -> Ink {
    let scale = table_scale((w, h)).max(0.001);
    let mut ink = Ink::new();
    ink.add(|p| {
        p.translate(w / 2. - FOCUS.0 * scale, h / 2. - FOCUS.1 * scale)
            .scale(scale, scale)
    });
    ink
}

fn layer(draw: impl Fn() -> Painter + 'static) -> CanvasView {
    canvas(draw)
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w_full()
        .h_full()
        .pointer_events(PointerEvents::None)
}

pub fn background(area: Signal<Pos>) -> impl IntoElement {
    layer(move || cosmos::sky(area.get()))
}

pub fn table(play: Play, area: Signal<Pos>) -> View {
    let lights = computed(move || Lights::from_table(play.table.get()));
    let preview = coach::preview(play);
    let aiming = computed(move || {
        let side = play.motion.get().cradle(play.table.get())?;
        play.flipper_held(side).then_some(side)
    });
    view()
        .flex_1()
        .relative()
        .min_h(px(0.))
        .min_w(px(0.))
        .label("Ion Harbor pinball table. Hold the ball to launch. During play, tap the left, middle or right third to nudge left, up or right.")
        .on_layout(move |frame: &Bounds<Points>| {
            area.set((frame.size.width.0, frame.size.height.0))
        })
        .child(layer(move || {
            let mut ink = stage(area.get());
            cabinet::draw(&mut ink);
            rails::tracks(&mut ink);
            ink.0
        }))
        .child(layer(move || {
            let mut ink = stage(area.get());
            let state = lights.get();
            fixtures::draw(&mut ink, state);
            rails::draw(&mut ink, state);
            inserts::instruments(&mut ink, state);
            if aiming.get().is_some() && let Some(plan) = preview.get() {
                plan.draw(&mut ink);
            }
            ink.0
        }))
        .child(layer(move || {
            let mut ink = stage(area.get());
            let plan = preview.get();
            let table = play.table.get();
            let motion = play.motion.get();
            if table.is_live() && !table.status().tilt_active() && !table.recovering() {
                cues::draw(&mut ink, lights.get(), motion.cue_ticks);
            }
            live::draw(&mut ink, table, (play.pull(), motion, plan.as_deref()));
            ink.0
        }))
}
