//! The current objective pulses on the game clock. Draw it behind the
//! ball and its trail without repainting the static table each frame.
use std::f32::consts::TAU;

use nsh_core::prelude::*;
use pinball_core::{FIXTURES, Lane, SENSORS, SHOT_PATHS, Shot, TableEvent};

use super::{
    Lights,
    ink::{Ink, Pos, screen},
};
use crate::feedback::Motion;

pub(super) fn fuel_label(ink: &mut Ink, (x, y): Pos, needed: bool) {
    // The rightmost switch leaves a gap beside the blue ramp.
    let tint = if needed { 0x93ffbb } else { 0x66e8ad };
    ink.line(&[(x + 15., y), (x + 44., y)], (15., rgba(0x05172bea)));
    ink.line(
        &[(x + 13., y - 3.), (x + 10., y), (x + 13., y + 3.)],
        (2., rgb(tint)),
    );
    ink.word(("FUEL", (x + 32., y + 4.)), (12, tint));
}

pub(super) fn draw(ink: &mut Ink, lights: Lights, ticks: u32) {
    let level = if reduce_motion() {
        0.8
    } else {
        0.5 + 0.5 * (TAU * ticks as f32 / Motion::CUE_PERIOD as f32).cos()
    };
    if lights.refuel {
        fuel(ink, lights.riding, level);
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

fn fuel(ink: &mut Ink, riding: Option<Shot>, level: f32) {
    for sensor in SENSORS {
        let (x, y) = screen(sensor.center);
        match sensor.event {
            TableEvent::Refuel(_) => {
                let w = sensor.half_width - 2.;
                let strip = [(x - w, y), (x + w, y)];
                ink.glow(((x, y), 14.), 0x25f79000 | (60. + 115. * level) as u32);
                ink.line(&strip, (2.8, rgb(0x83ffba)));
                // Only a downward crossing closes a fuel switch.
                let arrow = [(x - 2.6, y - 10.), (x, y - 7.), (x + 2.6, y - 10.)];
                ink.line(
                    &arrow,
                    (1.9, rgba(0x84ffb900 | (95. + 160. * level) as u32)),
                );
            }
            TableEvent::Lane(Lane::Bonus) if riding == Some(Shot::LaunchRamp) => {
                ink.glow(((x, y), 18.), 0x25f79000 | (70. + 105. * level) as u32);
            }
            _ => {}
        }
    }
}
