//! A marked blade on the scoring switch. Its axle spans the rails, and
//! the ball, shadows and spinner share the track's projected crest.
use std::f32::consts::TAU;

use nsh_core::prelude::*;
use pinball_core::{SHOT_PATHS, Shot, ShotPath};

use super::ink::{Ink, Pos, elevated, linear, screen};
use crate::feedback::Motion;

fn ramp() -> &'static ShotPath {
    SHOT_PATHS
        .iter()
        .find(|p| p.shot == Shot::LaunchRamp)
        .expect("launch ramp")
}

fn crest() -> (Pos, f32) {
    let path = ramp();
    let (i, height) = path.crest();
    let project = |k| elevated(path.point(k), path.height(k));
    let (x, y) = project(i - 1);
    let (u, v) = project(i + 1);
    (elevated(path.point(i), height), (v - y).atan2(u - x))
}

pub(super) fn guide(ink: &mut Ink, level: f32) {
    let (x, y) = screen(ramp().mouth);
    let alpha = (70. + 180. * level) as u32;
    ink.glow(((x, y), 35.), 0x26ef9b00 | (alpha / 2));
    ink.glow((crest().0, 25.), 0x40ffa500 | alpha);
    // Lead the eye up the actual approach. Leave the RAMP sign visible.
    for offset in [19., 27., 35.] {
        let v = y - offset;
        let chevron = [(x - 5., v + 2.), (x, v - 2.), (x + 5., v + 2.)];
        ink.line(&chevron, (4., rgba(0x061e32dd)));
        ink.line(&chevron, (2.4, rgba(0x86ffb800 | alpha)));
    }
}

pub(super) fn draw(ink: &mut Ink, ticks: u32) {
    let (center, angle) = crest();
    let remaining = ticks as f32 / Motion::DURATION as f32;
    // Coast to rest at a whole number of turns with zero final speed.
    let phase = if ticks == 0 || reduce_motion() {
        0.
    } else {
        -5. * TAU * remaining * remaining
    };
    ink.local(center, angle);
    if ticks > 0 {
        ink.glow(((0., 0.), 26.), 0x30ffc200 | (remaining * 235.) as u32);
    }
    let axle = [(0., -10.), (0., 10.)];
    ink.line(&axle, (4.6, rgb(0x021021)));
    ink.line(&axle, (1.8, rgb(0xc6edff)));
    for y in [-10., 10.] {
        ink.disc(((0., y), 3.2), rgb(0x031225));
        ink.disc(((0., y), 2.25), rgb(0x85a9c3));
        ink.disc(((0., y), 1.25), rgb(0xe7fffa));
    }
    blade(ink, phase, ticks > 0);
    ink.restore();
}

fn blade(ink: &mut Ink, phase: f32, lit: bool) {
    let w = (7.4 * phase.cos()).abs().max(0.85);
    let face = [(-w, -7.), (w, -7.), (w, 7.), (-w, 7.), (-w, -7.)];
    ink.line(&face, (3.2, rgb(0x031321)));
    let (light, dark) = if lit {
        (0xd8ffbb, 0x39f4aa)
    } else {
        (0x68f6ba, 0x0cad87)
    };
    let tint = linear((-w, -6.), (w, 6.), &[light, dark]);
    ink.shape(&face, tint);
    let edge = if phase.sin() >= 0. { -w } else { w };
    ink.line(&[(edge, -6.5), (edge, 6.5)], (1.25, rgb(0xecfff5)));
    let bolt = [
        (0., -5.4),
        (w * 0.46, -5.4),
        (0.02 * w, -0.8),
        (0.55 * w, -0.8),
        (-w * 0.31, 5.7),
        (-w * 0.05, 0.9),
        (-w * 0.55, 0.9),
    ];
    ink.shape(&bolt, rgb(0x05243a));
}
