//! The current objective pulses on the game clock. Draw it behind the
//! ball and its trail without repainting the static table each frame.
use nsh_core::prelude::reduce_motion;
use std::f32::consts::TAU;

use pinball_core::{FIXTURES, SENSORS, SHOT_PATHS};

use super::{
    Lights,
    ink::{Ink, screen},
};
use crate::feedback::Motion;

pub(super) fn draw(ink: &mut Ink, lights: Lights, ticks: u32) {
    let level = if reduce_motion() {
        0.8
    } else {
        0.5 + 0.5 * (TAU * ticks as f32 / Motion::CUE_PERIOD as f32).cos()
    };
    if lights.refuel {
        super::spinner::guide(ink, level);
    } else if lights.paths != 0 && lights.riding.is_none() {
        // Emphasize the entrance first. Once the ball is aboard,
        // show the actual lanes, bumpers or targets that score.
        for path in SHOT_PATHS {
            if lights.paths & (1 << path.shot as u8) == 0 {
                continue;
            }
            let p = screen(path.mouth);
            let r = path.radius + 6.;
            let edge = (2.5, 0xffd56100 | (145. * level) as u32);
            super::rails::shot_ring(ink, (path.shot, p, r), edge);
            ink.glow((p, r * 1.55), rgba_gold(level));
        }
    } else {
        contacts(ink, lights, level);
    }
}

fn rgba_gold(level: f32) -> u32 {
    0xffc64400 | (115. * level) as u32
}

fn contacts(ink: &mut Ink, lights: Lights, level: f32) {
    for (i, f) in FIXTURES.iter().enumerate() {
        if lights.fixtures & !lights.down & (1 << i) != 0 {
            let (x, y) = screen(f.start);
            let (u, v) = screen(f.end);
            let center = ((x + u) / 2., (y + v) / 2.);
            ink.glow((center, f.radius + 17.), rgba_gold(level));
        }
    }
    for (i, sensor) in SENSORS.iter().enumerate() {
        if lights.sensors & (1 << i) != 0 {
            ink.glow((screen(sensor.center), 17.), rgba_gold(level));
        }
    }
}
