use nsh_core::prelude::*;
use pinball_core::Side;

use crate::{
    Session, art, controls, hud, menu,
    records::{Section, key_name},
    theme::*,
};

pub(super) fn game(session: Session, (w, h): (f32, f32), handheld: bool) -> View {
    if !handheld && w >= 890. && h >= 580. {
        desktop(session, (w, h))
    } else if w > h && w >= 550. {
        landscape(session, (w, h))
    } else {
        portrait(session, (w, h))
    }
}

fn desktop(session: Session, (w, h): (f32, f32)) -> View {
    let side = (w * 0.205).clamp(222., 288.);
    let gap = ((w - 2. * side - h * art::ASPECT) / 4.).clamp(18., 65.);
    let middle = (h - 24.) * art::ASPECT;
    const MIN_PANEL: f32 = 544.;
    let height = (h * 0.82).clamp(MIN_PANEL, 738.);
    // Distribute spare height between the five sections, keeping the
    // instruments still when mission text wraps or an award appears.
    let instruments = view()
        .flex_shrink_0()
        .gap(px(10. + (height - MIN_PANEL) / 4.))
        .child(art::logo(side.min(258.)))
        .child(hud::scoreboard(session, side))
        .child(hud::instruments(session.status));
    let left = view()
        .w(px(side))
        .h(px(height))
        .justify_between()
        .child(instruments)
        .child(hud::mission(session.status))
        .child(hud::messages(session));
    let right = view()
        .w(px(side))
        .h(px(height))
        .justify_between()
        .child(
            row()
                .gap_2()
                .child(controls::sound_button(session.audio, false))
                .child(controls::pause_button(session.play)),
        )
        .child(
            view()
                .gap_3()
                .child(controls::launch(session.play, session.records, false))
                .child(shot_guide(session)),
        )
        .child(
            view()
                .gap_2()
                .child(menu::link(session, Section::Guide, false))
                .child(menu::link(session, Section::Scores, false))
                .child(menu::link(session, Section::Keys, false))
                .child(hud::build_id().text_center()),
        );
    row()
        .flex_1()
        .justify_center()
        .px_3()
        .py_3()
        .gap(px(gap))
        .child(left)
        .child(
            table(session)
                .w(px(middle.min(w - 24. - 2. * side - 2. * gap)))
                .h_full(),
        )
        .child(right)
}

fn shot_guide(session: Session) -> impl IntoElement {
    let live = computed(move || session.play.table.get().is_live());
    let charging = computed(move || session.play.pull().is_some());
    dynamic(move || {
        if live.get() {
            hud::active(session)
        } else if charging.get() {
            hud::charging(session)
        } else {
            keyboard_guide(session)
        }
    })
}

fn keyboard_guide(session: Session) -> View {
    let mut panel = tile().p_4().gap_2().child(label("CONTROLS"));
    for (title, keys) in [
        ("Flippers", &[0, 1][..]),
        ("Launch", &[2][..]),
        ("Nudge", &[3, 5, 4][..]),
        ("Pause", &[][..]),
    ] {
        let mut group = row().gap_1().child(typeface(title, 14., ICE).flex_1());
        for &index in keys {
            group = group.child(keycap(move || key_name(session.records.keys()[index])));
        }
        if keys.is_empty() {
            group = group.child(keycap("Esc"));
        }
        panel = panel.child(group);
    }
    panel.child(rule()).child(typeface(
        move || {
            if session.status.get().pending_mission().is_some() {
                "Launch again to continue your mission."
            } else {
                "At full charge, hold a flipper to aim."
            }
        },
        13.,
        MUTED,
    ))
}

fn portrait(session: Session, (w, h): (f32, f32)) -> View {
    let play = session.play;
    let status = session.status;
    let margin = if h >= 700. { 12. } else { 6. };
    let head = row()
        .gap(px(6.))
        .child(hud::compact_score(status))
        .child(menu::link(session, Section::Guide, true))
        .child(controls::sound_button(session.audio, true))
        .child(controls::pause_button(play).flex_grow(0.).min_w(px(105.)));
    let pad_height = (h * 0.09).clamp(58., 76.);
    // Only use surplus vertical space. Never take pixels from the table.
    let table_height = (w.min(640.) - 12.) / art::ASPECT;
    let room_for_key = h - 2. * margin - pad_height - table_height >= 230.;
    let pads = row()
        .gap(px(6.))
        .child(controls::flipper(play, Side::Left).h(px(pad_height)))
        .child(controls::launch(play, session.records, true).h(px(pad_height)))
        .child(controls::flipper(play, Side::Right).h(px(pad_height)));
    view().flex_1().items_center().child(
        view()
            .flex_1()
            .w_full()
            .max_w(px(640.))
            .py(px(margin))
            .px(px(6.))
            .gap(px(6.))
            .child(head)
            .child(hud::compact_stats(status))
            .child(room_for_key.then(|| hud::shot_key(session)))
            .child(hud::warning(session.records))
            .child(table(session).flex_1())
            .child(
                hud::compact_mission(session, true)
                    .min_h(px(54.))
                    .justify_center(),
            )
            .child(pads),
    )
}

fn landscape(session: Session, (w, h): (f32, f32)) -> View {
    let play = session.play;
    let status = session.status;
    let side = ((w - h * art::ASPECT - 30.) * 0.5).clamp(151., 255.);
    let pad_height = (h * 0.22).clamp(64., 96.);
    let left = view()
        .w(px(side))
        .gap(px(6.))
        .h_full()
        .child(
            row()
                .gap_2()
                .child(controls::sound_button(session.audio, true))
                .child(controls::pause_button(play)),
        )
        .child(
            view()
                .child(
                    row().gap_1().child(hud::compact_score(status)).child(
                        digits(move || format!("×{}", status.get().multiplier), 14.)
                            .text_color(rgb(CYAN)),
                    ),
                )
                .child(hud::side_stats(status)),
        )
        .child(hud::warning(session.records))
        .child(view().flex_1())
        .child(row().child(controls::flipper(play, Side::Left).h(px(pad_height))));
    let right = view()
        .w(px(side))
        .gap(px(6.))
        .h_full()
        .child(
            row()
                .gap_2()
                .justify_between()
                .child(art::logo((side - 60.).min(155.)))
                .child(menu::link(session, Section::Guide, true)),
        )
        .child(hud::compact_mission(session, false))
        .child(view().flex_1())
        .child(row().child(controls::launch(play, session.records, true)))
        .child(row().child(controls::flipper(play, Side::Right).h(px(pad_height))));
    row()
        .flex_1()
        .p_2()
        .gap(px(6.))
        .justify_center()
        .child(left)
        .child(
            table(session)
                .h_full()
                .flex_1()
                .max_w(px(h * art::ASPECT + 20.)),
        )
        .child(right)
}

fn table(session: Session) -> View {
    let play = session.play;
    let over = computed(move || play.game_over());
    view()
        .min_h(px(0.))
        .relative()
        .child(controls::playfield(play))
        .child(dynamic(move || {
            (over.get() || play.paused()).then(|| {
                let game_over = over.get();
                let title = if game_over { "Game over" } else { "Paused" };
                let message = if game_over {
                    format!("Final score {}", hud::number(session.status.get().score))
                } else {
                    "Your ball is safe.".to_owned()
                };
                view()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .bg(rgba(0x050c1a86))
                    .rounded(px(26.))
                    .child(
                        tile()
                            .p_4()
                            .gap_3()
                            .items_center()
                            .bg(rgb(0x101f39))
                            .child(typeface(title, 22., ICE).font_weight(FontWeight::BOLD))
                            .child(typeface(message, 14., MUTED).text_center())
                            .child(
                                accent()
                                    .px_4()
                                    .on_press(move || {
                                        if game_over {
                                            play.restart()
                                        } else {
                                            play.toggle_pause()
                                        }
                                    })
                                    .child(
                                        typeface(
                                            if game_over { "New game" } else { "Resume" },
                                            15.,
                                            DEEP,
                                        )
                                        .font_weight(FontWeight::BOLD),
                                    ),
                            ),
                    )
            })
        }))
}
