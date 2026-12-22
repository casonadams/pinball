//! Start Web Audio in the browser gesture itself. The first shot can be
//! scheduled while the device is waking up, without an async file decode.
use std::{cell::RefCell, rc::Rc};

use nsh_core::prelude::{cleanup, effect};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState,
    js_sys::{Promise, Reflect},
    wasm_bindgen::JsValue,
};

use super::{Audio, Cue, synth::RATE};
use crate::web;

struct Output {
    context: AudioContext,
    clips: Vec<(Cue, AudioBuffer)>,
    pending: Option<AudioBufferSourceNode>,
}

fn settle(result: Result<Promise, JsValue>) {
    if let Ok(promise) = result {
        spawn_local(async move {
            // A blocked resume can be retried on the next gesture.
            let _ = JsFuture::from(promise).await;
        });
    }
}

impl Output {
    fn wake(slot: &mut Option<Self>) {
        if slot
            .as_ref()
            .is_none_or(|out| out.context.state() == AudioContextState::Closed)
        {
            *slot = AudioContext::new().ok().map(|context| Self {
                context,
                clips: Vec::new(),
                pending: None,
            });
        }
        if let Some(out) = slot
            && out.context.state() != AudioContextState::Running
        {
            settle(out.context.resume());
        }
    }

    fn buffer(&mut self, cue: Cue) -> Result<AudioBuffer, JsValue> {
        if let Some((_, clip)) = self.clips.iter().find(|(kind, _)| *kind == cue) {
            return Ok(clip.clone());
        }
        let samples = cue.samples();
        let clip = self
            .context
            .create_buffer(1, samples.len() as u32, RATE as f32)?;
        clip.copy_to_channel(&samples, 0)?;
        self.clips.push((cue, clip.clone()));
        Ok(clip)
    }

    fn play(&mut self, cue: Cue, pitch: f32) -> Result<(), JsValue> {
        let source = self.context.create_buffer_source()?;
        source.set_buffer(Some(&self.buffer(cue)?));
        source.playback_rate().set_value(pitch);
        let gain = self.context.create_gain()?;
        gain.gain().set_value(cue.volume());
        source.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&self.context.destination())?;
        // Keep at most one cue queued during a phone interruption.
        if self.context.state() == AudioContextState::Running {
            self.pending = None;
        } else if let Some(previous) = self.pending.replace(source.clone()) {
            let _ = web_sys::AudioScheduledSourceNode::stop(&previous);
        }
        source.start()
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        settle(self.context.close());
    }
}

pub(super) fn player(audio: Audio) -> impl Fn(Cue, f32) {
    let supported = web_sys::window()
        .and_then(|window| Reflect::get(&window, &"AudioContext".into()).ok())
        .is_some_and(|ctor| ctor.is_function());
    audio.unavailable.set(!supported);
    let output = Rc::new(RefCell::new(None::<Output>));
    let active = Rc::clone(&output);
    let muted = Rc::new(std::cell::Cell::new(audio.muted()));
    let silent = Rc::clone(&muted);
    effect(move || {
        let was_muted = silent.replace(audio.muted());
        if silent.get() {
            active.borrow_mut().take();
        } else if was_muted && supported {
            Output::wake(&mut active.borrow_mut());
        }
    });
    if supported {
        let gesture = Rc::clone(&output);
        web::listen(
            &[
                "pointerdown",
                "touchstart",
                "pointerup",
                "touchend",
                "keydown",
                "click",
            ],
            move |_| {
                if !muted.get() {
                    Output::wake(&mut gesture.borrow_mut());
                }
            },
        );
    }
    let close = Rc::clone(&output);
    cleanup(move || {
        close.borrow_mut().take();
    });
    move |cue, pitch| {
        if let Some(out) = output.borrow_mut().as_mut() {
            let _ = out.play(cue, pitch);
        }
    }
}
