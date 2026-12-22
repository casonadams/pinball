mod art;
mod controls;
mod feedback;
mod guidance;
mod hud;
mod layout;
mod menu;
mod play;
mod records;
mod sound;
mod theme;
#[cfg(target_arch = "wasm32")]
mod web;

use nsh_core::{element::desktop::window, platform::Idiom, prelude::*};
use pinball_core::Status;

#[native_module("pinball/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, Copy)]
struct Session {
    play: play::Play,
    records: records::Records,
    status: Memo<Status>,
    audio: sound::Audio,
}

#[component]
pub fn App() -> impl IntoElement {
    let play = play::Play::new();
    let records = records::Records::new(play);
    let session = Session {
        play,
        records,
        status: computed(move || play.table.get().status()),
        audio: sound::Audio::new(play, records),
    };
    let area = signal((0., 0.));
    let focus = element_ref();
    let handheld = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    let overlay = computed(move || play.paused() || play.game_over());
    // Changing a panel or dismissing an overlay unmounts the focused button. Keep Escape
    // and Tab inside the game even when the previous control has disappeared.
    effect(move || {
        let _ = records.section.get();
        let _ = overlay.get();
        if area.get().0 > 0. {
            focus.focus();
        }
    });
    window().id("main").content(move || {
        let screen = view().flex_1().bg(rgb(0x080f20)).p_safe_area().child(
            view()
                .flex_1()
                .focusable(true)
                .element_ref(&focus)
                .on_layout(move |frame: &Bounds<Points>| {
                    let (w, h) = (frame.size.width.0, frame.size.height.0);
                    if w <= 0. || h <= 0. {
                        return;
                    }
                    let (old_w, old_h) = area.get();
                    if old_w > 0. && handheld && (old_w > old_h) != (w > h) {
                        play.pause();
                    }
                    area.set((w, h));
                })
                .child(art::background(area))
                .child(dynamic(move || {
                    let (w, h) = area.get();
                    match records.section.get() {
                        Some(page) => menu::panel(session, page, (w, h)),
                        None => layout::game(session, (w, h), handheld),
                    }
                })),
        );
        controls::input(play, records, screen)
    })
}
