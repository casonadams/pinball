use std::collections::BTreeMap;

use nsh_core::{
    TouchPhase, TouchPoint,
    element::TouchEvent,
    keyboard::{KeyCapture, KeyEvent},
    keymap::{Key, Keystroke, Modifiers},
    prelude::*,
};
use pinball_core::{Nudge, Side};

use crate::{
    art::{self, Icon, icon},
    play::{Action, PAD_ACTIONS, Play, Release, Source},
    records::{Records, key_name, valid_key},
    sound::Audio,
    theme::*,
};

const ACTIONS: [Action; 6] = [
    Action::Flip(Side::Left),
    Action::Flip(Side::Right),
    Action::Launch,
    Action::Nudge(Nudge::Left),
    Action::Nudge(Nudge::Right),
    Action::Nudge(Nudge::Up),
];

pub(super) fn input(play: Play, records: Records, view: View) -> View {
    let active =
        computed(move || capture(records.keys().into_iter().map(binding).chain([Key::Escape])));
    let editing = capture(
        ('a'..='z')
            .chain('0'..='9')
            .chain(['/', '.', ' ', '^'])
            .map(binding)
            .chain([Key::Escape]),
    );
    let paused = capture([Key::Escape]);
    let game_over = computed(move || play.game_over());
    view.capture_keys(move || {
        if records.section.get().is_some() {
            if records.editing.get().is_some() {
                editing.clone()
            } else {
                paused.clone()
            }
        } else if game_over.get() {
            KeyCapture::None
        } else if play.paused() {
            paused.clone()
        } else {
            active.get()
        }
    })
    .on_key_down(move |event: &KeyEvent| {
        if event.repeat || !event.default_prevented {
            return;
        }
        let name = event.key.as_str();
        if records.section.get().is_some() {
            menu_key(records, name);
        } else if let Some(action) = gameplay_key(records, name) {
            play.press(action, key_source(event));
        }
    })
    .on_key_up(move |event: &KeyEvent| {
        play.release(Release {
            source: &key_source(event),
            canceled: event.cancelled,
        });
    })
    .on_touch(move |event: &TouchEvent| {
        if matches!(event.phase, TouchPhase::End | TouchPhase::Cancel) {
            for point in event.points.iter().filter(|point| point.changed) {
                play.release(Release {
                    source: &Source::touch(point),
                    canceled: event.phase == TouchPhase::Cancel,
                });
            }
        }
    })
}

fn menu_key(records: Records, name: &str) {
    match (records.editing.get(), name) {
        (Some(_), "Escape") => records.edit(None),
        (None, "Escape") => records.close(),
        (Some(index), _) => {
            if let Some(key) = character(name) {
                records.rebind(index, key);
            }
        }
        _ => {}
    }
}

fn gameplay_key(records: Records, name: &str) -> Option<Action> {
    if name == "Escape" {
        return Some(Action::Pause);
    }
    let key = character(name)?;
    let index = records
        .keys()
        .iter()
        .position(|&assigned| assigned == key)?;
    Some(ACTIONS[index])
}

fn capture(keys: impl IntoIterator<Item = Key>) -> KeyCapture {
    KeyCapture::keys(keys.into_iter().map(|key| Keystroke {
        key,
        modifiers: Modifiers::default(),
    }))
}

fn binding(key: char) -> Key {
    if key == '^' { Key::Up } else { Key::Char(key) }
}

fn character(name: &str) -> Option<char> {
    match name {
        "ArrowUp" => Some('^'),
        name if name.len() == 1 => {
            let key = char::from(name.as_bytes()[0].to_ascii_lowercase());
            valid_key(key).then_some(key)
        }
        _ => None,
    }
}

fn key_source(event: &KeyEvent) -> Source {
    Source::Key(if event.code.is_empty() {
        event.key.clone()
    } else {
        event.code.clone()
    })
}

pub(super) fn pause_button(play: Play) -> View {
    button()
        .flex_1()
        .on_press(move || {
            if play.game_over() {
                play.restart();
            } else {
                play.toggle_pause();
            }
        })
        .child(dynamic(move || {
            icon(
                if play.paused() || play.game_over() {
                    Icon::Play
                } else {
                    Icon::Pause
                },
                CYAN,
            )
        }))
        .child(
            typeface(
                move || {
                    if play.game_over() {
                        "New game"
                    } else if play.paused() {
                        "Resume"
                    } else {
                        "Pause"
                    }
                },
                14.,
                ICE,
            )
            .font_weight(FontWeight::SEMIBOLD),
        )
}

fn sound_state(audio: Audio) -> (&'static str, Icon, u32) {
    if audio.unavailable() {
        ("Sound unavailable", Icon::Muted, PEACH)
    } else if audio.muted() {
        ("Unmute", Icon::Muted, CYAN)
    } else if audio.blocked() {
        ("Retry sound", Icon::Muted, PEACH)
    } else {
        ("Mute", Icon::Speaker, CYAN)
    }
}

pub(super) fn sound_button(audio: Audio, compact: bool) -> View {
    let title = move || sound_state(audio).0;
    let pad = button()
        .test_id("sound-toggle")
        .disabled(move || audio.unavailable())
        .on_press(move || audio.toggle())
        .label(title)
        .child(dynamic(move || {
            let (_, symbol, color) = sound_state(audio);
            icon(symbol, color)
        }));
    if compact {
        pad.w(px(46.))
    } else {
        pad.px_3().max_w(px(136.)).child(
            typeface(title, 14., ICE)
                .font_weight(FontWeight::SEMIBOLD)
                .text_center()
                .flex_shrink(1.),
        )
    }
}

pub(super) fn flipper(play: Play, side: Side) -> View {
    let name = if side == Side::Left {
        "Left flipper"
    } else {
        "Right flipper"
    };
    hold_pad(play, PAD_ACTIONS[side as usize])
        .flex_1()
        .label(name)
        .bg(move || {
            rgb(if play.flipper_held(side) {
                0x197d80
            } else {
                0x15354e
            })
        })
        .border_color(move || {
            rgb(if play.flipper_held(side) {
                CYAN
            } else {
                0x347678
            })
        })
        .child(typeface(name, 15., ICE).font_weight(FontWeight::BOLD))
}

// Use the fitted table, excluding the empty space around it on wide screens.
fn nudge_zone((w, h): (f32, f32), at: Point<Points>) -> Option<Nudge> {
    let (width, height) = art::table_size((w, h));
    let x = at.x.0 - w / 2.;
    let y = at.y.0 - h / 2.;
    if width <= 0. || x.abs() > width / 2. || y.abs() > height / 2. {
        return None;
    }
    Some(if x < -width / 6. {
        Nudge::Left
    } else if x > width / 6. {
        Nudge::Right
    } else {
        Nudge::Up
    })
}

fn finish_tap(
    starts: &mut BTreeMap<u32, Point<Points>>,
    phase: TouchPhase,
    point: &TouchPoint,
) -> Option<Point<Points>> {
    match phase {
        TouchPhase::Start => {
            starts.insert(point.id, point.location);
        }
        TouchPhase::Cancel => {
            starts.remove(&point.id);
        }
        TouchPhase::Move | TouchPhase::End => {
            let start = *starts.get(&point.id)?;
            let dx = point.location.x.0 - start.x.0;
            let dy = point.location.y.0 - start.y.0;
            if dx.hypot(dy) > nsh_core::input::PRESS_SLOP.0 {
                starts.remove(&point.id);
            } else if phase == TouchPhase::End {
                return starts.remove(&point.id);
            }
        }
    }
    None
}

pub(super) fn playfield(play: Play) -> View {
    let area = signal((0., 0.));
    let field = element_ref();
    let taps = stored(BTreeMap::new());
    let live = computed(move || !play.paused() && play.table.get().is_live());
    effect(move || {
        if !live.get() {
            taps.with(BTreeMap::clear);
        }
    });
    art::table(play, area)
        .element_ref(&field)
        .on_touch(move |event: &TouchEvent| {
            if play.paused() || play.game_over() {
                return;
            }
            // Only a completed tap that started on the table can nudge.
            // A thumb sliding in from a flipper still owns just its pad.
            for p in event
                .points
                .iter()
                .filter(|p| p.changed && Some(p.target) == field.node())
            {
                if !live.get() {
                    if event.phase == TouchPhase::Start && art::on_launcher(area.get(), p.location)
                    {
                        play.press(Action::Launch, Source::touch(p));
                    }
                    continue;
                }
                let tap = taps.with(|pending| finish_tap(pending, event.phase, p));
                if let Some(direction) = tap.and_then(|at| nudge_zone(area.get(), at)) {
                    play.press(Action::Nudge(direction), Source::touch(p));
                }
            }
        })
}

fn launch_label(play: Play, records: Records, compact: bool) -> String {
    if let Some(percent) = play.charge_percent() {
        return format!("Charge {percent}%");
    }
    if play.game_over() {
        return "Game over".to_owned();
    }
    if play.paused() {
        return "Paused".to_owned();
    }
    if play.table.get().is_live() {
        return "Ball in play".to_owned();
    }
    if compact {
        "Hold to launch".to_owned()
    } else {
        format!("Hold {} to launch", key_name(records.keys()[2]))
    }
}

pub(super) fn launch(play: Play, records: Records, compact: bool) -> View {
    let label = move || launch_label(play, records, compact);
    let ready = move || !play.table.get().is_live() && !play.game_over() && !play.paused();
    let pad = hold_pad(play, PAD_ACTIONS[2])
        .on_press(move |event: &PressEvent| play.activate_launcher(event.clicks == 0))
        .flex_1()
        .label(label)
        .border_color(move || rgb(if ready() { CYAN } else { BORDER }))
        .bg(move || {
            rgb(if play.charge_percent().is_some() {
                0xf8c57d
            } else if ready() {
                CYAN
            } else {
                0x12243e
            })
        })
        .child(
            (!compact)
                .then(|| dynamic(move || icon(Icon::Rocket, if ready() { DEEP } else { CYAN }))),
        )
        .child(
            typeface(label, if compact { 13. } else { 16. }, ICE)
                .text_color(move || rgb(if ready() { DEEP } else { ICE }))
                .text_center()
                .font_weight(FontWeight::BOLD),
        )
        .child(dynamic(move || {
            play.charge_percent().map(|percent| {
                view()
                    .absolute()
                    .bottom(px(2.))
                    .left(px(0.))
                    .h(px(4.))
                    .rounded(px(4.))
                    .bg(rgb(0x126573))
                    .w(relative(percent as f32 / 100.))
            })
        }));
    if compact {
        pad
    } else {
        pad.flex_grow(0.).min_h(px(56.))
    }
}

fn hold_pad(play: Play, (id, action): (&'static str, Action)) -> View {
    // A generic pressed style can outlive a lost pointer release. Both
    // the pad and the painted arm take their pressed state from Play.
    pad_button()
        .test_id(id)
        .disabled(move || {
            play.paused()
                || play.game_over()
                || (matches!(action, Action::Launch) && play.table.get().is_live())
        })
        .role(AccessibilityRole::Button)
        // The host can deliver a button press even when it has no
        // identifiable touch point for the gesture.
        .on_press_down(move |event: &PressEvent| {
            if event.clicks != 0 {
                play.button_down(action);
            }
        })
        .on_press_up(move || play.button_up(action))
        .on_touch(move |event: &TouchEvent| {
            if event.phase == TouchPhase::Start {
                for point in event.points.iter().filter(|point| point.changed) {
                    play.press(action, Source::touch(point));
                }
            }
        })
}
