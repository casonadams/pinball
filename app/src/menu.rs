use nsh_core::prelude::*;

use crate::{
    Session,
    art::{Icon, icon},
    hud,
    records::{ACTIONS, Records, Section, key_name},
    theme::*,
};

pub(super) fn link(session: Session, section: Section, mobile: bool) -> View {
    let (symbol, title) = match section {
        Section::Guide if mobile => (Icon::Menu, "Menu"),
        Section::Guide => (Icon::Guide, "How to play"),
        Section::Scores => (Icon::Trophy, "High scores"),
        Section::Keys => (Icon::Keys, "Key bindings"),
    };
    let button = button()
        .label(title)
        .on_press(move || {
            session.play.pause();
            session.records.show(section);
        })
        .child(icon(symbol, CYAN));
    if mobile {
        return button.w(px(46.));
    }
    button
        .px_3()
        .child(
            typeface(title, 14., ICE)
                .font_weight(FontWeight::SEMIBOLD)
                .flex_1(),
        )
        .child(icon(Icon::Arrow, MUTED))
}

pub(super) fn panel(session: Session, section: Section, compact: bool) -> View {
    let records = session.records;
    let top = row()
        .justify_between()
        .child(
            button()
                .px_3()
                .on_press(move || records.close())
                .child(icon(Icon::Back, CYAN))
                .child(typeface("Back to table", 14., ICE).font_weight(FontWeight::SEMIBOLD)),
        )
        .child(crate::controls::sound_button(session.audio, false));
    let mut tabs = row().gap_2();
    for (page, title) in [
        (Section::Guide, "Guide"),
        (Section::Scores, "Scores"),
        (Section::Keys, "Keys"),
    ] {
        let tab = if section == page { accent() } else { button() };
        tabs = tabs.child(
            tab.flex_1().on_press(move || records.show(page)).child(
                typeface(title, 14., if section == page { DEEP } else { ICE })
                    .font_weight(FontWeight::BOLD),
            ),
        );
    }
    let content = match section {
        Section::Guide => guide(records),
        Section::Scores => scores(records),
        Section::Keys => keys(records),
    };
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .p(px(if compact { 8. } else { 22. }))
        .child(
            tile()
                .w_full()
                .max_w(px(640.))
                .h_full()
                .max_h(px(700.))
                .p(px(if compact { 12. } else { 24. }))
                .gap(px(if compact { 8. } else { 16. }))
                .child(top)
                .child(tabs)
                .child(hud::warning(records))
                .child(scroll().flex_1().min_h(px(0.)).child(content)),
        )
}

fn heading(name: &'static str) -> Text {
    typeface(name, 22., ICE)
        .font_weight(FontWeight::BOLD)
        .role(AccessibilityRole::Header)
}

const TABLE_TIPS: [(&str, &str, u32); 10] = [
    (
        "Ramp gate",
        "Hold right for a safe return. For a bank shot, press left after the ball enters the blue ramp. Hold left alone for the orange mission targets or both for the red hazards on the right. Keep left held to catch either return.",
        0x72dcff,
    ),
    (
        "Orbit",
        "Leave left released for the upper lanes and bumpers. After a mission, shoot Orbit again. Once the ball enters, hold left to hit the blue multiplier targets, select another mission and catch on the left.",
        0x77f6b3,
    ),
    (
        "Science",
        "Hit all three orange targets as a Cadet. Start Science at the ramp and drop nine targets. Use both Orbit exits for blue and gold, then the orange ramp exit for pink. The ball can pass through any slot marked with a check.",
        PEACH,
    ),
    (
        "Combo",
        "Link Orbit, Ramp and Hyperspace in any order for 100,000. Reach a new route within six seconds of each shot. Watch the three lamps at the bottom right.",
        PEACH,
    ),
    (
        "Lane lights",
        "Tap either flipper to shift the lights in both three-lane rows. Fill a row to double its bumper value for a minute, up to ×8. Mission goals count actual crossings.",
        CYAN,
    ),
    (
        "Fuel",
        "Cross the six green switches below the mission targets, complete the green bank at the top or pass the bonus lane to refuel. The highest refill is on the left.",
        0x77f6b3,
    ),
    (
        "Reflex",
        "Green rings last five seconds. Repeat a ramp or Hyperspace shot while lit for a 25,000-point reflex award.",
        0x77f6b3,
    ),
    (
        "Hyperspace",
        "Hold left for the usual return. Hold right during the ride to take the fuel switch and bonus lane, then catch on the right. Each entry moves you toward the jackpot, center post, extra ball and Gravity Well.",
        0xc596ff,
    ),
    (
        "Wormholes",
        "Hit a destination switch and follow its cyan ring. Matching the numbered pocket lights Replay. A different one redirects your ball.",
        CYAN,
    ),
    (
        "Kickbacks",
        "Each glowing side lane kicks the ball back once. Complete the red targets on that side to light it again.",
        0x77f6b3,
    ),
];

fn guide(records: Records) -> View {
    let mut list = view().gap_3().p_1().child(heading("How to play"));
    let [left, right, launch, nudge_left, nudge_right, up] = records.keys().map(key_name);
    let launch_tip = format!(
        "Hold {launch}, the launch pad or the ball in the shooter lane. Release to launch. Tap for a quick shot. The side lights show your pull. Try the third skill switch for 75,000 once per ball."
    );
    let flip_tip = format!(
        "Use {left} and {right} or the flipper pads. Only the upstroke drives a shot. Hold to catch a return. Release to let it roll, then flip as the ball crosses a colored mark."
    );
    let nudge_tip = format!(
        "Tap the left or right third of the playfield to nudge that way. Tap the middle to nudge up. The keys are {nudge_left} for left, {up} for up and {nudge_right} for right. Three quick nudges tilt the table and disable scoring and flippers for this ball."
    );
    for (title, body, color) in [
        ("Launch", launch_tip.as_str(), CYAN),
        (
            "Choose your opening",
            "Pull to 100%. As a Cadet, hold left for Target Practice, right for Launch Training or neither for Re-entry Training. Release the launcher, then hold right to catch.",
            PEACH,
        ),
        ("Flippers", flip_tip.as_str(), CYAN),
        (
            "Make the shot",
            "From a catch, flip on blue after about a third of a second for the ramp. Flip a little earlier or later on the right to reach the gold targets. Wait just over half a second for Orbit at the green tip or Hyperspace at the purple tip.",
            CYAN,
        ),
        (
            "Missions",
            "Hit an orange target on the left to select a mission. Hit all three for a special mission. Shoot the blue ramp to start and follow the gold markers. Fill the gold rank meter to earn a promotion.",
            PEACH,
        ),
    ].into_iter().chain(TABLE_TIPS).chain([
        ("Nudges", nudge_tip.as_str(), CYAN),
        (
            "Sound",
            "Sound starts with your first input. Use the speaker button to mute or unmute. A short chime confirms that sound is on.",
            CYAN,
        ),
        (
            "Three balls",
            "The first five seconds protect your launch once per ball. A clean drain pays a crash bonus. Finish the game to save your score in this browser.",
            PEACH,
        ),
        (
            "Pause",
            "Press Esc or use Pause. Leaving the page or rotating a phone pauses the game. Choose Resume when you’re ready.",
            CYAN,
        ),
    ]) {
        list = list.child(
            view()
                .gap_1()
                .child(typeface(title, 16., color).font_weight(FontWeight::BOLD))
                .child(typeface(body.to_owned(), 15., ICE)),
        );
    }
    list.pb_3()
}

fn scores(records: Records) -> View {
    let scores = records.scores();
    let mut list = view()
        .gap_3()
        .p_1()
        .child(heading("High scores"))
        .child(typeface(
            "Your top ten finished games in this browser.",
            14.,
            MUTED,
        ));
    if scores.is_empty() {
        return list.child(
            view()
                .items_center()
                .gap_3()
                .py_8()
                .child(icon(Icon::Trophy, PEACH))
                .child(
                    typeface("No completed games yet.", 16., ICE).font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    typeface("Play through all three balls to set a score.", 14., MUTED)
                        .text_center(),
                ),
        );
    }
    for (i, score) in scores.iter().enumerate() {
        let medal = if i == 0 { PEACH } else { MUTED };
        list = list
            .child(
                row()
                    .gap_3()
                    .h(px(38.))
                    .child(
                        typeface(format!("{:02}", i + 1), 15., medal)
                            .tabular_nums()
                            .font_weight(FontWeight::BOLD),
                    )
                    .child((i == 0).then(|| icon(Icon::Trophy, PEACH)))
                    .child(view().flex_1())
                    .child(digits(
                        hud::number(*score),
                        if *score > 1_000_000_000_000 { 14. } else { 21. },
                    )),
            )
            .child(rule());
    }
    list
}

fn keys(records: Records) -> View {
    let mut list = view().gap_2().p_1().child(heading("Key bindings")).child(
        typeface(
            move || {
                if records.conflict() {
                    "That key is already assigned. Try a different key."
                } else if records.editing.get().is_some() {
                    "Press a letter, number, /, ., Space, or Up. Esc cancels."
                } else {
                    "Choose an action, then press a new key."
                }
            },
            14.,
            MUTED,
        )
        .role(AccessibilityRole::Status)
        .text_color(move || rgb(if records.conflict() { PEACH } else { MUTED })),
    );
    for (index, name) in ACTIONS.iter().copied().enumerate() {
        list = list.child(
            button()
                .px_3()
                .justify_between()
                .border_color(move || {
                    rgb(if records.editing.get() == Some(index) {
                        CYAN
                    } else {
                        BORDER
                    })
                })
                .on_press(move || records.edit(Some(index)))
                .child(typeface(name, 15., ICE))
                .child(keycap(move || {
                    if records.editing.get() == Some(index) {
                        "Press a key".to_owned()
                    } else {
                        key_name(records.keys()[index])
                    }
                })),
        );
    }
    list.child(
        button()
            .mt_2()
            .on_press(move || records.reset_keys())
            .child(typeface("Reset bindings", 14., CYAN).font_weight(FontWeight::SEMIBOLD)),
    )
}
