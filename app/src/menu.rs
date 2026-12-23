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
        Section::Shots => (Icon::Aim, "Shot map"),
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

pub(super) fn panel(session: Session, section: Section, (w, h): (f32, f32)) -> View {
    let compact = w < 650. || h < 550.;
    let records = session.records;
    let mut top = row().justify_between().child(
        button()
            .px_3()
            .on_press(move || records.close())
            .child(icon(Icon::Back, CYAN))
            .child(typeface("Back to table", 14., ICE).font_weight(FontWeight::SEMIBOLD)),
    );
    let content = if section == Section::Shots {
        top = top.child(
            button()
                .px_3()
                .on_press(move || records.show(Section::Guide))
                .child(icon(Icon::Guide, CYAN))
                .child(typeface("Guide text", 14., ICE).font_weight(FontWeight::BOLD)),
        );
        // A player looking for fuel should see the climb from the arm
        // they were holding, without having to page through the map.
        let refill = crate::guidance::aim_at_spinner(session.status.get()).then(|| {
            session
                .play
                .motion
                .get()
                .aiming
                .map_or(pinball_core::Side::Right, |(side, _)| side)
        });
        crate::art::shot_map((w, h), refill)
    } else {
        top = top.child(crate::controls::sound_button(session.audio, false));
        pages(session, section)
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
                .child(content),
        )
}

fn pages(session: Session, section: Section) -> View {
    let records = session.records;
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
        Section::Guide | Section::Shots => guide(session),
        Section::Scores => scores(records),
        Section::Keys => keys(records),
    };
    view()
        .flex_1()
        .min_h(px(0.))
        .gap_2()
        .child(tabs)
        .child(hud::warning(records))
        .child(scroll().flex_1().min_h(px(0.)).child(content))
}

fn heading(name: &'static str) -> Text {
    typeface(name, 22., ICE)
        .font_weight(FontWeight::BOLD)
        .role(AccessibilityRole::Header)
}

const SHOT_TIPS: [(&str, &str, u32); 11] = [
    (
        "Read the table",
        "Look below the flippers for the next shot and your progress. Catch the ball to see a dotted gold path. Release, then flip as the ball reaches the gold ring on the flipper. Earlier or later flips change the shot.",
        PEACH,
    ),
    (
        "Make the shot",
        "From a catch, release and flip on blue just over half a second later for the ramp. For the upper bumpers, flip before blue on the right or just past it on the left. Wait for the green tip for Orbit or purple for Hyperspace.",
        CYAN,
    ),
    (
        "Upper right",
        "From a left catch, flip between blue and purple. Aim between the cyan bumper and the pink plates to reach red. Flip a little later to hit pink. From the right, flip just past red for pink, then a little later for the low red plate.",
        PEACH,
    ),
    (
        "Missions",
        "Hit an orange target on the left to select a mission. Hit all three for a special mission. Shoot the blue ramp to start. Follow the gold pulse and arrows. Fill the rank meter to earn a promotion.",
        PEACH,
    ),
    (
        "After a drain",
        "Launch again with fresh fuel. Your mission, stage and hits carry over to the next ball. The clocks pause at the launcher. Running out of fuel or tilting ends an active mission.",
        CYAN,
    ),
    (
        "Short shots",
        "The ball has to clear the crest to score. If it rolls back, watch the gold chevrons. An early blue shot from a catch rolls toward the opposite flipper. Short Orbit returns left and short Hyper returns right.",
        0x72dcff,
    ),
    (
        "Switch sides",
        "Tap right on blue. On an angled shot, keep both flippers down until the ball exits the ramp toward the left. Catch left and shoot blue again to come back right. Straighter shots follow the outside rail to the right.",
        CYAN,
    ),
    (
        "Ramp gate",
        "Hold right for a safe return. For a bank shot, press left after the ball enters the blue ramp. Hold left alone for the orange mission targets or both for the red hazards on the right. Keep left held to catch either return.",
        0x72dcff,
    ),
    (
        "Orbit",
        "Hold right at the green tip for the near lane and bumpers. Tap instead and keep both down through the gate for the middle and far lanes. Hold left during the ride for the blue multiplier targets and a left catch.",
        0x77f6b3,
    ),
    (
        "Science",
        "Hit all three orange targets as a Cadet. Start Science at the ramp and drop nine targets. Use the Orbit gate for blue, the orange ramp exit for gold and the regular Orbit for pink. A checked slot lets the ball through.",
        PEACH,
    ),
    (
        "Combo",
        "Link Orbit, Ramp and Hyperspace in any order for 100,000. Reach a new route within six seconds of each shot. Watch the three lamps at the bottom right.",
        PEACH,
    ),
];

const TABLE_TIPS: [(&str, &str, u32); 8] = [
    (
        "Lane lights",
        "Tap a flipper to shift the lights. Fill a row to double its bumper value for a minute, up to ×8. Cross the top lanes downhill. The three lanes below the cyan bumper and the pink Space Warp switch work both ways.",
        CYAN,
    ),
    (
        "Fuel",
        "From either catch, flip on blue. Clear the green spinner at the ramp crest for 33 seconds. Any exit works. At 11 seconds, green arrows light the ramp. The small green switches on the left top up in both directions.",
        0x77f6b3,
    ),
    (
        "Flags and Space Warp",
        "Shoot through the orange flags for spins. Flip just past red on the right for a chance to spin twice. For Space Warp, aim at the pink star left of the ramp. The green ramp spinner only refills fuel.",
        0xffb380,
    ),
    (
        "Reflex",
        "Green rings last five seconds. Repeat a ramp or Hyperspace shot while lit for a 25,000-point reflex award.",
        0x77f6b3,
    ),
    (
        "Hyperspace",
        "Hold left at the purple tip for the usual return. Keep both down through the gate for the red hazards on the left. Hold right for the bonus lane and a right catch. Five climbs light the Gravity Well.",
        0xc596ff,
    ),
    (
        "Numbered pockets",
        "Shoot into the opening from below. Glancing shots pass by. From a catch, flip on yellow for 1, red for 2 or just past yellow for 3. A late shot just before the green tip can also reach 3.",
        0xffd67b,
    ),
    (
        "Wormholes",
        "Match the cyan ring to light Replay. A different pocket redirects your ball. Watch the exit arrows. Hold left for exits 1 and 3, right for 2.",
        CYAN,
    ),
    (
        "Kickbacks",
        "Each glowing side lane kicks the ball back once. Complete the red targets on that side to light it again.",
        0x77f6b3,
    ),
];

fn guide(session: Session) -> View {
    let records = session.records;
    let toggle = button()
        .px_3()
        .on_press(move || records.show(Section::Shots))
        .child(icon(Icon::Aim, CYAN))
        .child(typeface("Shot map", 14., ICE).font_weight(FontWeight::BOLD));
    let mut guide = view().gap_3().p_1().child(
        row()
            .justify_between()
            .child(view().child(heading("How to play")).child(hud::build_id()))
            .child(toggle),
    );
    let audio = session.audio;
    if audio.can_choose_clips() {
        let title = move || {
            if audio.clips.get() {
                "Use automatic sound"
            } else {
                "Use audio clips"
            }
        };
        guide = guide.child(
            view()
                .gap_1()
                .child(
                    button()
                        .px_3()
                        .on_press(move || audio.clips.set(!audio.clips.get()))
                        .label(title)
                        .child(icon(Icon::Speaker, CYAN))
                        .child(typeface(title, 14., ICE).font_weight(FontWeight::SEMIBOLD)),
                )
                .child(typeface(
                    move || {
                        if audio.muted() {
                            "Unmute to hear a test chime."
                        } else {
                            "No sound? Switch output to test a chime."
                        }
                    },
                    13.,
                    MUTED,
                )),
        );
    }
    guide.child(instructions(records))
}

fn instructions(records: Records) -> View {
    let mut list = view().gap_3();
    let [left, right, launch, nudge_left, nudge_right, up] = records.keys().map(key_name);
    let launch_tip = format!(
        "Hold {launch}, the launch pad or the ball in the shooter lane. Release to launch. A strong pull carries the ball around the top bend. Short pulls roll back. Switches 1–2 return right and 3–6 return left. Try switch 3 for 75,000 once per ball."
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
            "Pull to 100%. Hold left for Target Practice and keep holding left to catch. Hold right for Launch Training or neither for Re-entry Training. Both return right. Gold chevrons show where to catch.",
            PEACH,
        ),
        ("Flippers", flip_tip.as_str(), CYAN),
    ].into_iter().chain(SHOT_TIPS).chain(TABLE_TIPS).chain([
        ("Nudges", nudge_tip.as_str(), CYAN),
        (
            "Sound",
            "Sound starts with your first input. Tap the speaker to mute or unmute. Listen for a chime when sound comes on. An orange muted speaker means playback was blocked. Tap it to retry.",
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
