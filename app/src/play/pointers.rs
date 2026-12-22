//! The window sees pointer releases in capture before a child can stop the
//! event on its way to the NSH web host. Reconcile missed releases on the
//! next display frame, only for the duration of a held control.
use std::{cell::RefCell, collections::HashMap, rc::Rc};

use nsh_core::prelude::*;
use web_sys::{
    Event, PointerEvent, TouchEvent,
    wasm_bindgen::{JsCast, closure::Closure},
};

use super::{Play, Release, Source};

#[derive(Default)]
struct Pointers {
    down: HashMap<u32, bool>,
}

impl Pointers {
    fn observe(&mut self, event: Event) {
        if let Some(p) = event.dyn_ref::<PointerEvent>() {
            let id = p.pointer_id() as u32;
            match event.type_().as_str() {
                "pointerdown" => {
                    self.down.insert(id, p.pointer_type() == "touch");
                }
                "lostpointercapture" if p.buttons() != 0 => {}
                _ => {
                    self.down.remove(&id);
                }
            }
        } else if let Some(touch) = event.dyn_ref::<TouchEvent>()
            && touch.touches().length() == 0
        {
            // The last finger lifted even if a pointer event was lost.
            // A mouse button and a keyboard key have separate owners.
            self.down.retain(|_, finger| !*finger);
        }
    }

    fn reconcile(&self, play: Play) {
        let mut released = play.flippers.with(|holds| {
            holds
                .iter()
                .flat_map(|hold| hold.touches.iter().copied())
                .filter(|id| !self.down.contains_key(id))
                .collect::<Vec<_>>()
        });
        if let Some(id) = charging_touch(play)
            && !self.down.contains_key(&id)
        {
            released.push(id);
        }
        for id in released {
            // Only the regular release path can fire the plunger.
            play.release(Release {
                source: &Source::Touch(id),
                canceled: true,
            });
        }
    }
}

fn charging_touch(play: Play) -> Option<u32> {
    play.charge.with(|charge| match charge.as_ref()?.source {
        Source::Touch(id) => Some(id),
        Source::Key(_) => None,
    })
}

pub(super) fn watch(play: Play) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let pointers = Rc::new(RefCell::new(Pointers::default()));
    for name in [
        "pointerdown",
        "pointerup",
        "pointercancel",
        "lostpointercapture",
        "touchend",
        "touchcancel",
    ] {
        let active = Rc::clone(&pointers);
        let listener =
            Closure::<dyn FnMut(Event)>::new(move |event| active.borrow_mut().observe(event));
        let window = window.clone();
        if window
            .add_event_listener_with_callback_and_bool(
                name,
                listener.as_ref().unchecked_ref(),
                true,
            )
            .is_err()
        {
            return;
        }
        cleanup(move || {
            let _ = window.remove_event_listener_with_callback_and_bool(
                name,
                listener.as_ref().unchecked_ref(),
                true,
            );
        });
    }
    let held = computed(move || {
        charging_touch(play).is_some()
            || play
                .flippers
                .with(|holds| holds.iter().any(|hold| !hold.touches.is_empty()))
    });
    effect(move || {
        if held.get() {
            let active = Rc::clone(&pointers);
            let task = spawn(async move {
                loop {
                    next_frame().await;
                    active.borrow().reconcile(play);
                }
            });
            cleanup(move || task.cancel());
        }
    });
}
