//! The host normally delivers pointers. Some mobile browsers also deliver
//! TouchEvents when a pointer never reached the pad. Keep their identifiers
//! separate and send both through the same Play actions.
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use nsh_core::prelude::*;
use tokio::sync::mpsc;
use web_sys::{Element, PointerEvent, TouchEvent, wasm_bindgen::JsCast};

use super::{Action, PAD_ACTIONS, Play, Release, Source, flipper_index};
use crate::web;

#[derive(Default)]
struct Pointers {
    down: HashMap<u32, bool>,
}

impl Pointers {
    fn observe(&mut self, p: &PointerEvent) {
        let id = p.pointer_id() as u32;
        match p.type_().as_str() {
            "pointerdown" => {
                self.down.insert(id, p.pointer_type() == "touch");
            }
            "pointerup" | "pointercancel" => {
                self.down.remove(&id);
            }
            _ => {}
        }
    }

    fn reconcile(&self, play: Play) {
        let mut released = play.flippers.with(|holds| {
            holds
                .iter()
                .flat_map(|hold| &hold.0)
                .filter_map(pointer_id)
                .filter(|id| !self.down.contains_key(id))
                .collect::<Vec<_>>()
        });
        if let Some(id) = charging_pointer(play)
            && !self.down.contains_key(&id)
        {
            released.push(id);
        }
        for id in released {
            // An interrupted gesture must not launch a ball.
            play.release(Release {
                source: &Source::Touch(id),
                canceled: true,
            });
        }
    }
}

fn pointer_id(source: &Source) -> Option<u32> {
    if let Source::Touch(id) = source {
        Some(*id)
    } else {
        None
    }
}

fn charging_pointer(play: Play) -> Option<u32> {
    play.charge
        .with(|charge| pointer_id(&charge.as_ref()?.source))
}

fn pad(target: web_sys::EventTarget) -> Option<Action> {
    let element = target.dyn_into::<Element>().ok()?;
    let id = element
        .closest("[data-testid]")
        .ok()??
        .get_attribute("data-testid")?;
    PAD_ACTIONS
        .into_iter()
        .find(|(name, _)| *name == id)
        .map(|(_, action)| action)
}

enum Finger {
    Press(i32, Action),
    Release(i32, bool),
    AllLifted,
}

fn handled_by_pointer(play: Play, action: Action) -> bool {
    match action {
        Action::Flip(side) => play.flippers.with(|holds| {
            holds[flipper_index(side)]
                .0
                .iter()
                .any(|s| pointer_id(s).is_some())
        }),
        Action::Launch => charging_pointer(play).is_some(),
        Action::Pause | Action::Nudge(_) => false,
    }
}

impl Finger {
    fn apply(self, play: Play, active: &mut HashSet<i32>) {
        let release = |id, canceled| {
            play.release(Release {
                source: &Source::Finger(id),
                canceled,
            })
        };
        match self {
            Self::Press(id, action) if !play.paused() && !play.game_over() => {
                if !handled_by_pointer(play, action) {
                    active.insert(id);
                    play.press(action, Source::Finger(id));
                }
            }
            Self::Release(id, canceled) if active.remove(&id) => release(id, canceled),
            Self::AllLifted => {
                // A missing terminal event can never turn into a launch.
                for id in active.drain() {
                    release(id, true);
                }
            }
            _ => {}
        }
    }
}

fn touch_input(play: Play, pointers: Rc<RefCell<Pointers>>) {
    // Signals belong to the NSH runtime. Deliver native touches to a task
    // in that runtime, preserving their order even for a very quick tap.
    let (send, mut receive) = mpsc::unbounded_channel();
    web::listen(&["touchstart", "touchend", "touchcancel"], move |event| {
        let event = event.unchecked_ref::<TouchEvent>();
        let kind = event.type_();
        let changed = event.changed_touches();
        for index in 0..changed.length() {
            let Some(finger) = changed.item(index) else {
                continue;
            };
            let id = finger.identifier();
            if kind == "touchstart" {
                if let Some(action) = finger.target().and_then(pad) {
                    let _ = send.send(Finger::Press(id, action));
                }
            } else {
                let _ = send.send(Finger::Release(id, kind == "touchcancel"));
            }
        }
        if kind != "touchstart" && event.touches().length() == 0 {
            // The last finger lifted even if a pointer release was lost.
            pointers.borrow_mut().down.retain(|_, finger| !*finger);
            let _ = send.send(Finger::AllLifted);
        }
    });
    spawn(async move {
        let mut active = HashSet::new();
        while let Some(change) = receive.recv().await {
            change.apply(play, &mut active);
        }
    });
}

pub(super) fn watch(play: Play) {
    let pointers = Rc::new(RefCell::new(Pointers::default()));
    let active = Rc::clone(&pointers);
    // These are typed pointer listeners. Don't depend on the page exposing
    // the same PointerEvent constructor as the browser that sent the event.
    // Losing capture (for example when a label changes) is not a release.
    web::listen(
        &["pointerdown", "pointerup", "pointercancel"],
        move |event| {
            active.borrow_mut().observe(event.unchecked_ref());
        },
    );
    touch_input(play, Rc::clone(&pointers));
    let held = computed(move || {
        charging_pointer(play).is_some()
            || play.flippers.with(|holds| {
                holds
                    .iter()
                    .flat_map(|hold| &hold.0)
                    .any(|s| pointer_id(s).is_some())
            })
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
