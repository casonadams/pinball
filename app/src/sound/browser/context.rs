use super::{Cue, media::Playback};
use crate::sound::synth::RATE;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, js_sys::Promise,
    wasm_bindgen::JsValue,
};

pub(super) struct Mixer {
    context: AudioContext,
    clips: Vec<(Cue, AudioBuffer)>,
    pending: Option<AudioBufferSourceNode>,
    _playback: Option<Playback>,
}

impl Mixer {
    pub(super) fn new(playback: Option<Playback>) -> Result<Self, JsValue> {
        Ok(Self {
            context: AudioContext::new()?,
            clips: Vec::new(),
            pending: None,
            _playback: playback,
        })
    }

    pub(super) fn closed(&self) -> bool {
        self.context.state() == AudioContextState::Closed
    }

    pub(super) fn wake(&self) -> Result<Option<Promise>, JsValue> {
        if self.context.state() == AudioContextState::Running {
            return Ok(None);
        }
        self.context.resume().map(Some)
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

    pub(super) fn play(&mut self, cue: Cue, pitch: f32) -> Result<(), JsValue> {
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

impl Drop for Mixer {
    fn drop(&mut self) {
        if let Ok(promise) = self.context.close() {
            spawn_local(async move {
                let _ = JsFuture::from(promise).await;
            });
        }
    }
}
