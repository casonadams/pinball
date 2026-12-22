//! iOS versions without Audio Session support route Web Audio through the
//! ringer. Play the same short synthesized clips as media on those devices.
use web_sys::{
    Blob, BlobPropertyBag, HtmlAudioElement, Url,
    js_sys::{Array, Promise, Uint8Array},
    wasm_bindgen::JsValue,
};

use super::Cue;
use crate::sound::synth;

pub(super) struct Playback {
    session: JsValue,
    previous: String,
}

impl Playback {
    pub(super) fn request() -> Option<Self> {
        use web_sys::js_sys::Reflect;
        let navigator = web_sys::window()?.navigator();
        let session = Reflect::get(&navigator, &"audioSession".into()).ok()?;
        let key = JsValue::from_str("type");
        let previous = Reflect::get(&session, &key).ok()?.as_string()?;
        if !Reflect::set(&session, &key, &"playback".into()).ok()?
            || Reflect::get(&session, &key).ok()? != "playback"
        {
            return None;
        }
        Some(Self { session, previous })
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        use web_sys::js_sys::Reflect;
        let key = JsValue::from_str("type");
        if Reflect::get(&self.session, &key).is_ok_and(|v| v == "playback") {
            let _ = Reflect::set(&self.session, &key, &self.previous.as_str().into());
        }
    }
}

pub(super) fn apple_mobile() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let nav = window.navigator();
    // iPadOS can request the desktop site and identify itself as a Mac.
    match nav.platform().unwrap_or_default().as_str() {
        "iPhone" | "iPad" | "iPod" => true,
        "MacIntel" => nav.max_touch_points() > 1,
        _ => false,
    }
}

pub(super) struct Media {
    element: HtmlAudioElement,
    urls: Vec<(Option<Cue>, String)>,
}

impl Media {
    pub(super) fn new() -> Result<Self, JsValue> {
        Ok(Self {
            element: HtmlAudioElement::new()?,
            urls: Vec::new(),
        })
    }

    fn url(&mut self, cue: Option<Cue>) -> Result<&str, JsValue> {
        if let Some(i) = self.urls.iter().position(|(c, _)| *c == cue) {
            return Ok(&self.urls[i].1);
        }
        // Unlock this one element with a finite 10 ms silent clip in the
        // first gesture. Subsequent cues can also come from table events.
        let mut samples = vec![0.; synth::RATE as usize / 100];
        if let Some(sound) = cue {
            samples = sound.samples();
            for sample in &mut samples {
                *sample *= sound.volume();
            }
        }
        let data = Uint8Array::from(synth::encode(&samples).as_slice());
        let info = BlobPropertyBag::new();
        info.set_type("audio/wav");
        let blob = Blob::new_with_u8_array_sequence_and_options(&Array::of1(&data), &info)?;
        self.urls
            .push((cue, Url::create_object_url_with_blob(&blob)?));
        Ok(&self.urls.last().unwrap().1)
    }

    pub(super) fn play(&mut self, cue: Option<Cue>, pitch: f32) -> Result<Promise, JsValue> {
        let element = self.element.clone();
        element.set_src(self.url(cue)?);
        element.set_default_playback_rate(pitch.into());
        element.set_playback_rate(pitch.into());
        element.play()
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        let _ = self.element.pause();
        for (_, url) in &self.urls {
            let _ = Url::revoke_object_url(url);
        }
    }
}
