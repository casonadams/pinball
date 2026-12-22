//! Request playback and resume in the native gesture, before the browser
//! hands the input off to the game. No sound callback advances the table.
mod context;
mod media;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_core::prelude::{cleanup, effect, spawn};
use tokio::sync::mpsc;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    Element, Event,
    js_sys::{Array, Promise, Reflect},
    wasm_bindgen::{JsCast, JsValue},
};

use super::{Audio, Cue};
use crate::web;
use context::Mixer;
use media::{Media, Playback};

pub(super) fn can_choose_clips() -> bool {
    media::apple_mobile()
        && web_sys::window()
            .and_then(|w| Reflect::get(&w.navigator(), &"audioSession".into()).ok())
            .is_some_and(|session| session.is_object())
}

enum Output {
    Mix(Mixer),
    Media(Media),
}

impl Output {
    fn open(fallback: bool) -> Result<Self, JsValue> {
        if fallback {
            return Media::new().map(Self::Media);
        }
        let playback = Playback::request();
        if playback.is_none() && media::apple_mobile() {
            return Media::new().map(Self::Media);
        }
        Mixer::new(playback).map(Self::Mix)
    }

    fn play(&mut self, cue: Cue, pitch: f32) -> Result<Option<Promise>, JsValue> {
        match self {
            Self::Mix(mixer) => mixer.play(cue, pitch).map(|()| None),
            Self::Media(media) => media.play(Some(cue), pitch).map(Some),
        }
    }
}

struct Player {
    output: Option<Output>,
    muted: bool,
    clips: bool,
    enabling: bool,
    retry: Rc<Cell<bool>>,
    blocked: Rc<Cell<bool>>,
    report: mpsc::UnboundedSender<bool>,
    // Retire outstanding play/resume notifications when an element is
    // reused, or when the player mutes or leaves the page.
    pending: Rc<()>,
}

impl Player {
    fn close(&mut self) {
        self.pending = Rc::new(());
        if self.blocked.replace(false) {
            let _ = self.report.send(false);
        }
        self.enabling = false;
        self.output = None;
    }

    fn wake(&mut self) -> Result<Option<Promise>, JsValue> {
        let failed = self.blocked.get();
        if !failed && let Some(output) = &self.output {
            match output {
                Output::Mix(mixer) if !mixer.closed() => return mixer.wake(),
                Output::Media(_) => return Ok(None),
                _ => {}
            }
        }
        let fallback = self.clips
            || (failed && matches!(self.output, Some(Output::Mix(_))) && media::apple_mobile());
        self.output = None;
        let output = self.output.insert(Output::open(fallback)?);
        match output {
            Output::Mix(mixer) => mixer.wake(),
            Output::Media(media) => media.play(None, 1.).map(Some),
        }
    }

    fn configure(&mut self, muted: bool, clips: bool) {
        let enabling = std::mem::replace(&mut self.muted, muted) && !muted;
        let switched = std::mem::replace(&mut self.clips, clips) != clips;
        if switched || muted {
            self.close();
        }
        if muted {
            return;
        }
        if (switched || enabling) && self.output.is_none() {
            let attempt = self.wake();
            self.observe(attempt);
        }
        // A running context can still be inaudible on an iPhone. Let the
        // player hear the selected output without having to resume play.
        if switched && let Some(output) = self.output.as_mut() {
            let attempt = output.play(Cue::Lane, 1.);
            self.observe(attempt);
        }
    }

    fn observe(&mut self, attempt: Result<Option<Promise>, JsValue>) {
        if matches!(attempt, Ok(None)) && !self.blocked.get() {
            return;
        }
        self.pending = Rc::new(());
        let pending = Rc::downgrade(&self.pending);
        let blocked = Rc::clone(&self.blocked);
        let send = self.report.clone();
        spawn_local(async move {
            let failed = match attempt {
                Ok(Some(promise)) => playback_failed(promise).await,
                Err(_) => true,
                Ok(None) => false,
            };
            if pending.upgrade().is_some() && (blocked.replace(failed) != failed || failed) {
                let _ = send.send(failed);
            }
        });
    }

    fn gesture(&mut self, event: Event) {
        let speaker = on_speaker(&event);
        // A single tap delivers pointerup, touchend and a synthetic click.
        // Remember which toggle the player actually pressed. By touchend
        // the UI may already have changed from Mute to Unmute.
        let kind = event.type_();
        if matches!(kind.as_str(), "pointerdown" | "touchstart" | "keydown") {
            self.enabling = speaker && (self.muted || self.blocked.get());
            if speaker {
                self.retry.set(!self.muted && self.blocked.get());
            }
        }
        if speaker {
            if !self.enabling || matches!(kind.as_str(), "pointerdown" | "touchstart") {
                return;
            }
        } else if self.muted {
            return;
        }
        let attempt = self.wake();
        // Some devices only allow activation at the end of a touch.
        // Give the release its chance before reporting a blocked attempt.
        if attempt.is_err() && matches!(event.type_().as_str(), "pointerdown" | "touchstart") {
            return;
        }
        self.observe(attempt);
    }
}

// A denied AudioContext.resume() can stay pending forever. Allow another
// gesture to retry through media without waiting on an abandoned promise.
async fn playback_failed(attempt: Promise) -> bool {
    let Some(window) = web_sys::window() else {
        return true;
    };
    let mut timer = None;
    let timeout = Promise::new(&mut |_, reject| {
        timer = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(&reject, 1_500)
            .ok();
    });
    let race = Promise::race(&Array::of2(&attempt, &timeout));
    let failed = JsFuture::from(race).await.is_err();
    if let Some(id) = timer {
        window.clear_timeout_with_handle(id);
    }
    failed
}

fn on_speaker(event: &Event) -> bool {
    event
        .target()
        .and_then(|t| t.dyn_into::<Element>().ok())
        .is_some_and(|el| {
            el.closest("[data-testid=sound-toggle]")
                .ok()
                .flatten()
                .is_some()
        })
}

fn listen(output: &Rc<RefCell<Player>>) {
    let input = Rc::clone(output);
    web::listen(
        &[
            "pointerdown",
            "touchstart",
            "pointerup",
            "touchend",
            "keydown",
            "click",
        ],
        move |event| input.borrow_mut().gesture(event),
    );
    let visible = Rc::clone(output);
    web::listen(&["pagehide", "visibilitychange"], move |event| {
        if event.type_() == "pagehide"
            || web_sys::window()
                .and_then(|w| w.document())
                .is_some_and(|doc| doc.hidden())
        {
            visible.borrow_mut().close();
        }
    });
    let close = Rc::clone(output);
    cleanup(move || close.borrow_mut().close());
}

pub(super) fn player(audio: Audio) -> impl Fn(Cue, f32) {
    let supported = web_sys::window()
        .and_then(|window| Reflect::get(&window, &"AudioContext".into()).ok())
        .is_some_and(|ctor| ctor.is_function())
        || media::apple_mobile();
    audio.unavailable.set(!supported);

    let (report, mut results) = mpsc::unbounded_channel();
    let output = Rc::new(RefCell::new(Player {
        output: None,
        muted: audio.muted(),
        clips: false,
        enabling: false,
        retry: audio.retry.with(|retry| Rc::clone(retry)),
        blocked: Rc::new(Cell::new(false)),
        report,
        pending: Rc::new(()),
    }));
    spawn(async move {
        while let Some(blocked) = results.recv().await {
            audio.blocked.set(blocked);
        }
    });
    if supported {
        let active = Rc::clone(&output);
        effect(move || {
            active
                .borrow_mut()
                .configure(audio.muted(), audio.clips.get())
        });
        listen(&output);
    }
    move |cue, pitch| {
        let mut player = output.borrow_mut();
        if let Some(out) = player.output.as_mut() {
            let attempt = out.play(cue, pitch);
            player.observe(attempt);
        }
    }
}
