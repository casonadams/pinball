mod cabinet;
mod cosmos;
mod fixtures;
mod ink;
mod live;
mod rails;
mod symbols;
pub use symbols::{Icon, balls, icon, logo};

use nsh_core::prelude::*;
use pinball_core::{FIXTURES, SENSORS, SHOT_PATHS, Shot, Table, TableEvent};

use crate::play::Play;
use ink::{Ink, Pos};

pub const ASPECT: f32 = 332. / 524.;

#[derive(Default, Clone, Copy, PartialEq)]
struct Lights {
    lit: u64,
    fixtures: u64,
    sensors: u32,
    paths: u8,
    attack: u8,
    launch: u8,
    bonus: bool,
    extra: bool,
    ramp: bool,
    hyper: bool,
    destination: Option<Shot>,
}

impl Lights {
    fn from_table(table: Table) -> Self {
        let s = table.status();
        let mut result = Self {
            attack: s.attack_level,
            launch: s.launch_level,
            bonus: s.bonus_lane_lit,
            extra: s.extra_ball_lit,
            ramp: s.ramp_reflex_lit,
            hyper: s.hyperspace_reflex_lit,
            destination: s.wormhole_destination,
            ..Self::default()
        };
        for (i, f) in FIXTURES.iter().enumerate() {
            let Some(event) = f.kind.event() else {
                continue;
            };
            if let TableEvent::Target(t) = event {
                result.lit |= u64::from(table.target_lit(t)) << i;
            }
            result.fixtures |= u64::from(table.guides(event)) << i;
        }
        for (i, sensor) in SENSORS.iter().enumerate() {
            result.sensors |= u32::from(table.guides(sensor.event)) << i;
        }
        for path in SHOT_PATHS {
            result.paths |= u8::from(s.guides_shot(path.shot)) << (path.shot as u8);
        }
        result
    }
}

fn stage((w, h): Pos) -> Ink {
    let scale = (w / 332.).min(h / 524.).max(0.001);
    let mut ink = Ink::new();
    ink.add(|p| {
        p.translate(w / 2. - 150. * scale, h / 2. - 255. * scale)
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

pub fn table(play: Play) -> impl IntoElement {
    let area = signal((0., 0.));
    let lights = computed(move || Lights::from_table(play.table.get()));
    view()
        .flex_1()
        .relative()
        .min_h(px(0.))
        .min_w(px(0.))
        .label("Ion Harbor pinball table")
        .on_layout(move |frame: &Bounds<Points>| {
            area.set((frame.size.width.0, frame.size.height.0))
        })
        .child(layer(move || {
            let mut ink = stage(area.get());
            cabinet::draw(&mut ink);
            ink.0
        }))
        .child(layer(move || {
            let mut ink = stage(area.get());
            fixtures::draw(&mut ink, lights.get());
            rails::draw(&mut ink, lights.get());
            ink.0
        }))
        .child(layer(move || {
            let mut ink = stage(area.get());
            live::draw(
                &mut ink,
                play.table.get(),
                (play.charge_percent(), play.motion.get()),
            );
            ink.0
        }))
}
