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
use web_sys::{Element, EventTarget, PointerEvent, Touch, TouchEvent, wasm_bindgen::JsCast};

use super::{Action, Charge, PAD_ACTIONS, Play, Release, Source, flipper_index};
use crate::web;

// Capture runs before the host. Only a witnessed end can cancel a hold
// that is still present after the host handled that event.
#[derive(Default)]
struct Pointers {
    touches: HashMap<i32, Option<EventTarget>>,
    ended: HashSet<u32>,
    anonymous: Vec<(bool, Option<Action>)>,
}

impl Pointers {
    fn pointer(&mut self, kind: &str, p: &PointerEvent) -> Option<Change> {
        let id = p.pointer_id();
        // The host decodes the JSON number as f64 and casts to u32.
        let host = id.max(0) as u32;
        if kind == "pointerdown" {
            self.ended.remove(&host);
            if p.pointer_type() == "touch" {
                self.touches.insert(id, p.target());
            }
        } else {
            self.end(id);
        }
        if host == 0 && p.pointer_type() == "touch" {
            return self.anonymous_pointer(kind, p);
        }
        None
    }

    // A host keyed by a missing or shared ID can deliver the first
    // thumb's release to the last pad pressed. Keep the original pads
    // independent even when the browser sends no TouchEvents.
    fn anonymous_pointer(&mut self, kind: &str, p: &PointerEvent) -> Option<Change> {
        let pad = p
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(pad_action);
        let contact = (p.is_primary(), pad);
        if kind == "pointerdown" {
            self.anonymous.push(contact);
            let action = pad?;
            return Some(Change::Press(Source::Pad(action), action));
        }
        let i = self
            .anonymous
            .iter()
            .position(|c| *c == contact)
            .or_else(|| self.anonymous.iter().position(|c| c.0 == contact.0))?;
        let action = self.anonymous.remove(i).1?;
        let last = !self.anonymous.iter().any(|c| c.1 == Some(action));
        last.then_some(Change::Release(
            Source::Pad(action),
            kind == "pointercancel",
        ))
    }

    fn end(&mut self, id: i32) {
        self.touches.remove(&id);
        if id > 0 || !self.touches.keys().any(|id| *id <= 0) {
            self.ended.insert(id.max(0) as u32);
        }
    }

    fn touch(&mut self, event: &TouchEvent, send: &mpsc::UnboundedSender<Change>) {
        let kind = event.type_();
        let changed = event.changed_touches();
        for finger in (0..changed.length()).filter_map(|i| changed.item(i)) {
            let id = finger.identifier();
            let change = if kind == "touchstart" {
                let Some(action) = pad(event, &finger) else {
                    continue;
                };
                Change::Press(Source::Finger(id), action)
            } else {
                Change::Release(Source::Finger(id), kind == "touchcancel")
            };
            let _ = send.send(change);
        }
        if kind != "touchstart" {
            let all = event.touches().length() == 0;
            if !self.touches.is_empty() {
                self.lifted(event, all);
            }
            if all {
                self.anonymous.clear();
                let _ = send.send(Change::AllLifted);
            }
        }
    }

    fn lifted(&mut self, event: &TouchEvent, all: bool) {
        // Even when pointerup is lost, the last finger leaving one
        // target is a release for that target only. Keep the other
        // thumb and any mouse or keyboard holds independent.
        let target = event.target();
        if !all && (target.is_none() || event.target_touches().length() != 0) {
            return;
        }
        let lifted = self
            .touches
            .iter()
            .filter_map(|(&id, start)| (all || *start == target).then_some(id))
            .collect::<Vec<_>>();
        for id in lifted {
            self.end(id);
        }
    }
}

fn cancel_interrupted(play: Play, ended: &HashSet<u32>) {
    let missed = |source: &Source| matches!(source, Source::Touch { id, .. } if ended.contains(id));
    let mut released = play.flippers.with(|holds| {
        holds
            .iter()
            .flat_map(|hold| &hold.0)
            .filter(|s| missed(s))
            .cloned()
            .collect::<Vec<_>>()
    });
    if let Some(source) = play
        .charge
        .with(|c| c.as_ref().map(|c| &c.source).filter(|s| missed(s)).cloned())
    {
        released.push(source);
    }
    for source in released {
        play.release(Release {
            source: &source,
            canceled: true,
        });
    }
}

fn pad(event: &TouchEvent, finger: &Touch) -> Option<Action> {
    // Only hit-test on touchdown. A slide or a layout change must never
    // transfer an existing press to another control.
    let element = finger
        .target()
        .or_else(|| event.target())
        .and_then(|target| target.dyn_into::<Element>().ok())
        .or_else(|| {
            web_sys::window()?
                .document()?
                .element_from_point(finger.client_x() as f32, finger.client_y() as f32)
        })?;
    pad_action(element)
}

fn pad_action(element: Element) -> Option<Action> {
    let id = element
        .closest("[role=button]")
        .ok()??
        .get_attribute("data-testid")?;
    PAD_ACTIONS
        .into_iter()
        .find(|(name, _)| *name == id)
        .map(|(_, action)| action)
}

enum Change {
    Press(Source, Action),
    Release(Source, bool),
    AllLifted,
}

// A zero ID can represent several signed browser pointer IDs. The host
// keeps only the most recent path for it. Hand that hold to the actual
// finger without flipping again or restarting the launch timer.
fn claim_pad(play: Play, action: Action, source: Source) -> bool {
    match action {
        Action::Flip(side) => {
            let index = flipper_index(side);
            let pointer = play
                .flippers
                .with(|holds| holds[index].0.iter().filter_map(pad_owner).min());
            match pointer {
                Some(0) => play.flippers.update(|holds| {
                    let hold = &mut holds[index];
                    hold.0.retain(|s| pad_owner(s) != Some(0));
                    hold.press(source);
                }),
                Some(_) => return false,
                None => play.press(action, source),
            }
        }
        Action::Launch => {
            let owner = play
                .charge
                .with(|charge| charge.as_ref().map(|c| (pad_owner(&c.source), c.started)));
            match owner {
                Some((Some(0), started)) => play.charge.set(Some(Charge { source, started })),
                Some(_) => return false,
                None => play.press(action, source),
            }
        }
        Action::Pause | Action::Nudge(_) => return false,
    }
    true
}

// An unidentified button press can also be claimed by a real finger.
fn pad_owner(source: &Source) -> Option<u32> {
    match source {
        Source::Touch { id, .. } => Some(*id),
        Source::Activation | Source::Pad(_) => Some(0),
        Source::Key(_) | Source::Finger(_) => None,
    }
}

impl Change {
    fn apply(self, play: Play, active: &mut Vec<Source>) {
        match self {
            Self::Press(source, action) if !play.paused() && !play.game_over() => {
                if claim_pad(play, action, source.clone()) && !active.contains(&source) {
                    active.push(source);
                }
            }
            Self::Release(source, canceled) if active.contains(&source) => {
                active.retain(|s| *s != source);
                play.release(Release {
                    source: &source,
                    canceled,
                });
            }
            Self::AllLifted => {
                // A missing terminal event can never turn into a launch.
                for source in active.drain(..) {
                    play.release(Release {
                        source: &source,
                        canceled: true,
                    });
                }
            }
            _ => {}
        }
    }
}

pub(super) fn watch(play: Play) {
    let pointers = Rc::new(RefCell::new(Pointers::default()));
    let active = Rc::clone(&pointers);
    let (send, mut receive) = mpsc::unbounded_channel();
    let (wake, mut events) = mpsc::channel(1);

    // Losing capture (for example when a label changes) is not a release.
    web::listen(
        &[
            "pointerdown",
            "pointerup",
            "pointercancel",
            "touchstart",
            "touchend",
            "touchcancel",
        ],
        move |event| {
            let mut contacts = active.borrow_mut();
            let kind = event.type_();
            if kind.starts_with("touch") {
                contacts.touch(event.unchecked_ref(), &send);
            } else if let Some(change) = contacts.pointer(&kind, event.unchecked_ref()) {
                let _ = send.send(change);
            }
            if !contacts.ended.is_empty() {
                let _ = wake.try_send(());
            }
        },
    );
    // Only runtime tasks access signals. Process finger changes in order,
    // even during a quick tap, without waiting for the cleanup frame.
    spawn(async move {
        let mut active = Vec::new();
        while let Some(change) = receive.recv().await {
            change.apply(play, &mut active);
        }
    });
    spawn(async move {
        while events.recv().await.is_some() {
            // A normal host release must get the chance to fire the ball.
            next_frame().await;
            let ended = std::mem::take(&mut pointers.borrow_mut().ended);
            if !ended.is_empty() {
                cancel_interrupted(play, &ended);
            }
        }
    });
}
