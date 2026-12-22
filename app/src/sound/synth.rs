//! Original, short voices. Mix a decaying fundamental, a few partials
//! and a mechanical transient. Notes overlap into the next beat.
use std::f32::consts::TAU;

pub(super) const RATE: u32 = 24_000;
const PER_MS: usize = RATE as usize / 1000;

#[derive(Clone, Copy)]
enum Voice {
    Coil,
    Pop,
    Glass,
    Glide,
    Chord,
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cue {
    Flip,
    Nudge,
    Launch,
    Bumper,
    Sling,
    Target,
    Lane,
    Spinner,
    Ramp,
    Orbit,
    Hyper,
    Pocket,
    Skill,
    Ready,
    Start,
    Bank,
    Multiplier,
    Goal,
    Reward,
    Combo,
    Jackpot,
    Win,
    Promotion,
    Tilt,
    Save,
    Drain,
}

impl Cue {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) const ALL: [Self; 26] = [
        Self::Flip,
        Self::Nudge,
        Self::Launch,
        Self::Bumper,
        Self::Sling,
        Self::Target,
        Self::Lane,
        Self::Spinner,
        Self::Ramp,
        Self::Orbit,
        Self::Hyper,
        Self::Pocket,
        Self::Skill,
        Self::Ready,
        Self::Start,
        Self::Bank,
        Self::Multiplier,
        Self::Goal,
        Self::Reward,
        Self::Combo,
        Self::Jackpot,
        Self::Win,
        Self::Promotion,
        Self::Tilt,
        Self::Save,
        Self::Drain,
    ];

    pub(super) fn volume(self) -> f32 {
        match self {
            Self::Flip => 0.23,
            Self::Nudge => 0.27,
            Self::Target | Self::Spinner | Self::Lane => 0.21,
            Self::Bumper | Self::Sling | Self::Goal => 0.28,
            Self::Ready | Self::Pocket => 0.34,
            _ => 0.47,
        }
    }

    fn phrase(self) -> (Voice, usize, &'static [f32]) {
        use Voice::*;
        match self {
            Self::Flip => (Coil, 60, &[150.]),
            Self::Nudge => (Coil, 102, &[78.]),
            Self::Launch => (Glide, 208, &[132.]),
            Self::Bumper => (Pop, 119, &[412.]),
            Self::Sling => (Coil, 94, &[275.]),
            Self::Target => (Glass, 58, &[831.]),
            Self::Lane => (Glass, 82, &[988., 1319.]),
            Self::Spinner => (Pop, 41, &[1047., 1319., 1568.]),
            Self::Ramp => (Glide, 121, &[294., 440.]),
            Self::Orbit => (Glass, 66, &[392., 587., 784., 1175.]),
            Self::Hyper => (Glide, 112, &[659., 494., 330.]),
            Self::Pocket => (Low, 89, &[784., 392., 262.]),
            Self::Skill => (Glass, 72, &[659., 988., 1319.]),
            Self::Ready => (Glass, 100, &[440., 659.]),
            Self::Start => (Chord, 112, &[294., 440., 587.]),
            Self::Bank => (Glass, 93, &[784., 988., 1175., 1568.]),
            Self::Multiplier => (Chord, 100, &[330., 415., 494., 659.]),
            Self::Goal => (Pop, 112, &[659.]),
            Self::Reward => (Glass, 96, &[523., 784., 1047., 1568.]),
            Self::Combo => (Chord, 83, &[392., 587., 784., 988., 1175.]),
            Self::Jackpot => (Glass, 115, &[659., 988., 1319., 988., 1568., 1976.]),
            Self::Win => (Chord, 130, &[392., 494., 587., 784., 988.]),
            Self::Promotion => (Chord, 149, &[294., 392., 494., 587., 494., 784., 1175.]),
            Self::Tilt => (Low, 199, &[147., 123., 98.]),
            Self::Save => (Glass, 102, &[659., 523., 784.]),
            Self::Drain => (Low, 124, &[392., 294., 196.]),
        }
    }

    pub(super) fn samples(self) -> Vec<f32> {
        let (voice, millis, notes) = self.phrase();
        let step = millis * PER_MS;
        let count = match voice {
            Voice::Glass | Voice::Chord => step * 2,
            _ => step,
        };
        let mut mix = vec![0.; step * (notes.len() - 1) + count];
        let mut seed = 731u32;
        for (j, &hz) in notes.iter().enumerate() {
            let pitch = TAU * hz / RATE as f32;
            for (i, value) in mix[j * step..][..count].iter_mut().enumerate() {
                let t = i as f32 / count as f32;
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let grain = (seed as i32 as f32) / (i32::MAX as f32);
                let envelope = (i as f32 / 36.).min(1.) * (1. - t).powi(2);
                *value += voice.sample((pitch * i as f32, t), grain) * envelope;
            }
        }
        let peak = mix.iter().fold(1.0f32, |loud, s| loud.max(s.abs()));
        for sample in &mut mix {
            *sample *= (27_000. / 32_768.) / peak;
        }
        mix
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn wave(self) -> Vec<u8> {
        encode(&self.samples())
    }
}

impl Voice {
    fn sample(self, (phase, t): (f32, f32), grain: f32) -> f32 {
        match self {
            Self::Coil => {
                let snap = (1. - t * 4.).max(0.).powi(2);
                let p = phase * (2.1 - 0.88 * t);
                0.71 * p.sin() + 0.22 * (p * 2.67).sin() + 0.58 * snap * grain
            }
            Self::Pop => {
                let p = phase * (1.57 - 0.65 * t);
                p.sin() + 0.24 * (2.1 * p).sin() + 0.17 * (3. * p).sin()
            }
            Self::Glass => {
                phase.sin() + 0.26 * (phase * 2.01).sin() + 0.19 * (phase * 3.99).sin() * (1. - t)
            }
            Self::Glide => {
                let p = phase * (0.67 + 1.3 * t);
                p.sin() + 0.19 * (p * 1.995).sin() + 0.15 * grain * (1. - t)
            }
            Self::Chord => {
                0.76 * phase.sin()
                    + 0.31 * (1.502 * phase).sin()
                    + 0.23 * (0.5 * phase).sin()
                    + 0.14 * (2.01 * phase).sin()
            }
            Self::Low => {
                let p = phase * (1. - 0.38 * t);
                p.sin() + 0.32 * (1.01 * p).sin() + 0.18 * (2.98 * p).sin()
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn encode(samples: &[f32]) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut wav = Vec::with_capacity((44 + bytes) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(b"\x02\0\x10\0data");
    wav.extend_from_slice(&bytes.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&((sample * 32_768.) as i16).to_le_bytes());
    }
    wav
}
