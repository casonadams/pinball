use nsh_core::{canvas::CanvasTextAlign, prelude::*};
use pinball_core::{SHOT_PATHS, Shot, ShotPath};

use super::{
    Lights,
    fixtures::arrow,
    ink::{Ink, Pos, elevated, linear, screen, sphere},
};

pub fn tracks(ink: &mut Ink) {
    for path in SHOT_PATHS.iter().rev().filter(|path| !path.deck.is_empty()) {
        bridge(ink, path, legend(path.shot));
    }
}

pub fn gate_position(point: Pos) -> Pos {
    for path in &SHOT_PATHS {
        if let Some(index) = path.deck.iter().position(|&p| p == point) {
            return elevated(point, path.height(index + 1));
        }
    }
    screen(point)
}

pub fn draw(ink: &mut Ink, lights: Lights) {
    for path in SHOT_PATHS.iter().rev() {
        let shot = path.shot;
        let center = screen(path.mouth);
        if path.deck.is_empty() {
            pocket(ink, path, legend(shot));
        }
        let radius = path.radius;
        let guide = lights.paths & (1 << shot as u8) != 0;
        if lights.destination == Some(shot) {
            replay_marker(ink, center, radius);
        }
        if guide {
            guide_marker(ink, path, lights);
        }
        if lights.combo & (1 << shot as u8) != 0 {
            combo_lamp(ink, (center.0, center.1 - 10.6));
        }
        if reflex_lit(lights, shot) {
            let distance = radius + if guide { 6. } else { 3. };
            shot_ring(ink, (shot, center, distance), (1.5, 0x8bfa9a));
        }
    }
    // Illuminate the rails above the targets only while occupied. On
    // the bed the player can still read the switches under each bridge.
    if let Some(path) = SHOT_PATHS
        .iter()
        .find(|p| Some(p.shot) == lights.riding && !p.deck.is_empty())
    {
        occupied(ink, path);
    }
}

fn reflex_lit(lights: Lights, shot: Shot) -> bool {
    match shot {
        Shot::LaunchRamp => lights.ramp,
        Shot::Hyperspace => lights.hyper,
        _ => false,
    }
}

fn combo_lamp(ink: &mut Ink, marker: Pos) {
    ink.glow((marker, 12.), 0x58ffdeb9);
    ink.line(
        &[(marker.0 - 4., marker.1), (marker.0 + 4., marker.1)],
        (2.6, rgb(0x86ffde)),
    );
    ink.spark((marker, 4.), 0xffffff);
}

fn occupied(ink: &mut Ink, path: &ShotPath) {
    let track = projection(path);
    let tint = legend(path.shot).1 << 8;
    ink.line(&track, (16., rgba(tint | 0x35)));
    for side in [-1., 1.] {
        let edge = offset(&track, side * 8.4);
        ink.line(&edge, (4., rgba(0x031127bb)));
        ink.line(&edge, (2.25, rgba(tint | 0xf0)));
        ink.line(&edge, (0.8, rgba(0xecffffc9)));
    }
}

// The replay ring and mission hint can point to the same pocket.
fn replay_marker(ink: &mut Ink, center: Pos, radius: f32) {
    ink.ring((center, radius + 2.3), (1.7, rgb(0x5cffff)));
    for sign in [-1., 1.] {
        let x = center.0 + sign * (radius + 2.4);
        ink.disc(((x, center.1), 2.4), rgb(0xedffff));
    }
}

fn guide_marker(ink: &mut Ink, path: &ShotPath, lights: Lights) {
    let center = screen(path.mouth);
    let r = path.radius
        + if lights.destination == Some(path.shot) {
            5.5
        } else {
            3.
        };
    ink.glow((center, r * 1.7), 0xffcb4c35);
    shot_ring(ink, (path.shot, center, r), (1.85, 0xffdc74));
    let (x, y) = (center.0, center.1 + r + 3.);
    if let Some(remaining) = lights.remaining {
        ink.disc(((x, y), 6.9), rgb(0x081630));
        ink.disc(((x, y), 5.9), rgb(0xffdc74));
        ink.word((&remaining.to_string(), (x, y + 2.75)), (8, 0x0a1832));
    } else {
        arrow(ink, (x, y + 1.), 0xffdc74);
        arrow(ink, (x, y + 5.), 0xffdc74);
    }
}

fn shot_ring(ink: &mut Ink, (shot, center, r): (Shot, Pos, f32), (width, color): (f32, u32)) {
    // Keep the mouth of the track visible.
    if shot == Shot::LaunchRamp {
        ink.arc((center, r, -2., 3.68), (width, rgb(color)));
    } else {
        ink.ring((center, r), (width, rgb(color)));
    }
}

pub(super) const YELLOW: u32 = 0xffce49;
pub(super) const RED: u32 = 0xff5c7a;
pub(super) const GREEN: u32 = 0x55f998;

pub(super) fn legend(shot: Shot) -> (&'static str, u32) {
    match shot {
        Shot::LaunchRamp => ("RAMP", 0x41dfff),
        Shot::Hyperspace => ("HYPER", 0xc68aff),
        Shot::Orbit => ("ORBIT", 0x71efbf),
        Shot::YellowWormhole => ("1", YELLOW),
        Shot::RedWormhole => ("2", RED),
        Shot::GreenWormhole => ("3", GREEN),
        Shot::BlackHole => ("", 0x81adea),
        Shot::GravityWell => ("", 0x68a5d4),
    }
}

fn pocket(ink: &mut Ink, path: &ShotPath, (name, color): (&str, u32)) {
    let center = screen(path.mouth);
    let (x, y) = center;
    let r = path.radius;
    if let Some((u, v)) = path.intake() {
        // The hood is on the closed side. Aim along the short arrow
        // from the open side to trip the recessed switch.
        ink.local(center, u.atan2(-v));
        let rim = ((0., 0.), r - 1., 2.47, 6.95);
        ink.disc(
            ((0., 0.), r - 1.),
            sphere((0., 0.), r, &[0x010611, 0x050d23, 0x284667]),
        );
        ink.arc(rim, (5., rgb(0x030a1c)));
        ink.arc(rim, (3.4, rgb(0x6589ac)));
        ink.arc(rim, (1.7, rgb(color)));
        ink.line(&[(-4., -7.), (0., -8.), (4., -7.)], (0.8, rgba(0xffffffbb)));
        arrow(ink, (0., 10.5), color);
        ink.restore();
        ink.word((name, (x, y + 3.25)), (9, color));
        return;
    }
    ink.glow((center, r * 2.25), (color << 8) | 0x55);
    ink.disc(
        (center, r + 1.),
        linear((x, y - r), (x, y + r), &[0x8eabcb, 0x071322, 0x526190]),
    );
    ink.disc((center, r), rgb(0x070d22));
    ink.ring((center, r - 1.7), (1.65, rgb(color)));
    ink.ring((center, r - 4.3), (0.65, rgba((color << 8) | 0x98)));
    ink.disc(
        ((x, y + 1.3), r - 5.),
        sphere((x, y + 1.3), r - 5., &[0x020816, 0x060f26, 0x16244c]),
    );
    match path.shot {
        Shot::GravityWell => {
            ink.spark((center, 6.), 0x9bcffa);
        }
        Shot::BlackHole => {
            ink.local(center, -0.35);
            ink.line(
                &[(-17., -1.), (-9., 0.), (0., 2.), (9., 0.), (17., -1.)],
                (1.1, rgb(0x7dcef9)),
            );
            ink.restore();
        }
        _ => ink.word((name, (x, y + 2.8)), (8, color)),
    }
}

fn projection(path: &ShotPath) -> Vec<Pos> {
    (0..=path.deck.len())
        .map(|i| elevated(path.point(i), path.height(i)))
        .collect()
}

fn bridge(ink: &mut Ink, path: &ShotPath, (name, color): (&str, u32)) {
    let start = screen(path.mouth);
    let points = projection(path);
    supports(ink, path, &points);
    let lip: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| (x + 0.65, y + path.height(i).min(4.2)))
        .collect();
    ink.line(&lip, (20., rgba(0x03081bf2)));
    ink.line(&lip, (18.5, rgba(0x385174cb)));
    ink.line(&lip, (17., rgba(0x071025e9)));
    ink.line(&points, (18., rgba(0x0a19469a)));
    ink.line(&points, (15., rgba((color << 8) | 0x32)));
    ink.line(&points, (11., rgba(0x06102f66)));
    ink.line(&points, (7.5, rgba((color << 8) | 0x18)));

    for sign in [-1., 1.] {
        let edge = offset(&points, 8.4 * sign);
        ink.line(&edge, (4.25, rgb(0x081126)));
        ink.line(&edge, (2.9, rgb(0x385a7a)));
        ink.line(&edge, (1.85, rgb(color)));
        ink.line(
            &offset(&points, (8.4 * sign) - 0.65),
            (0.65, rgba(0xebfbffdc)),
        );
        let inside = offset(&points, 5.8 * sign);
        ink.line(&inside, (0.5, rgba((color << 8) | 0x80)));
        fittings(ink, &edge, color);
    }
    direction(ink, &points, color);
    entrance(ink, start, (name, color));
}

fn supports(ink: &mut Ink, path: &ShotPath, deck: &[Pos]) {
    let shadow: Vec<_> = (0..deck.len())
        .map(|i| {
            let (x, y) = screen(path.point(i));
            (x + path.height(i) * 0.25, y + 2.8)
        })
        .collect();
    ink.line(&shadow, (27., rgba(0x02062045)));
    ink.line(&shadow, (21., rgba(0x01061496)));
    let edge = offset(deck, 8.4);
    let mut last = deck[0];
    for (i, &(x, y)) in edge.iter().enumerate() {
        let height = path.height(i);
        if height < 8. || (x - last.0).hypot(y - last.1) < 58. {
            continue;
        }
        last = (x, y);
        let foot = (x + height * 0.08, y + height * 0.52 + 3.);
        ink.disc((foot, 4.6), rgb(0x051126));
        ink.disc(
            (foot, 3.6),
            sphere(foot, 3.6, &[0xc0e5f6, 0x4c678d, 0x172444]),
        );
        let strut = [(x, y), foot];
        ink.line(&strut, (5.5, rgb(0x061024)));
        ink.line(&strut, (3.7, rgb(0x425e82)));
        ink.line(&strut, (1.1, rgb(0x96bada)));
    }
}

fn fittings(ink: &mut Ink, edge: &[Pos], color: u32) {
    let mut last = edge[0];
    for &p in edge.iter().skip(1) {
        if (p.0 - last.0).hypot(p.1 - last.1) < 49. && p != edge[edge.len() - 1] {
            continue;
        }
        ink.disc((p, 2.6), rgb(0x08172e));
        ink.disc((p, 1.92), sphere(p, 1.92, &[0xffffff, 0x8ca5c5, 0x19345a]));
        ink.disc((p, 0.9), rgb(color));
        last = p;
    }
}

fn direction(ink: &mut Ink, points: &[Pos], color: u32) {
    let mut to_next = 42.;
    for edge in points.windows(2) {
        let ((x, y), (ex, ey)) = (edge[0], edge[1]);
        let length = (ex - x).hypot(ey - y);
        while to_next < length {
            let f = to_next / length;
            let center = (x + (ex - x) * f, y + (ey - y) * f);
            ink.local(center, (ex - x).atan2(y - ey));
            arrow(ink, (0., -3.), color);
            arrow(ink, (0., 1.), color);
            ink.restore();
            to_next += 57.;
        }
        to_next -= length;
    }
}

fn entrance(ink: &mut Ink, start: Pos, (name, color): (&str, u32)) {
    ink.local(start, 0.);
    ink.glow(((0., 0.), 23.), (color << 8) | 0x66);
    // Keep the nameplate inside the lit shot ring and the letters inside
    // the rails, even when the browser's bold system font is wider.
    ink.shape(
        &[
            (-8.5, -8.),
            (8.5, -8.),
            (15.5, -5.),
            (15.5, 5.),
            (12.5, 8.),
            (-12.5, 8.),
            (-15.5, 5.),
            (-15.5, -5.),
        ],
        linear((0., -8.), (0., 8.), &[0x193357, 0x071129, 0x050c1e]),
    );
    for sign in [-1., 1.] {
        ink.line(
            &[
                (8.5 * sign, -8.),
                (15.5 * sign, -5.),
                (15.5 * sign, 5.),
                (12.5 * sign, 8.),
            ],
            (2., rgb(color)),
        );
        ink.disc(((12.5 * sign, 8.), 1.65), rgb(0xe8fbff));
    }
    ink.add(|p| {
        p.fill_color(rgb(color))
            .font("800 9px sans-serif")
            .text_align(CanvasTextAlign::Center)
            .fill_text_max_width(name, 0., 3.2, px(26.))
    });
    ink.restore();
}

// Offset each joint along the bisector to keep both edges parallel through a bend.
fn offset(points: &[Pos], distance: f32) -> Vec<Pos> {
    let normals: Vec<_> = points
        .windows(2)
        .map(|edge| {
            let (dx, dy) = (edge[1].0 - edge[0].0, edge[1].1 - edge[0].1);
            let length = dx.hypot(dy);
            (-dy / length, dx / length)
        })
        .collect();
    points
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let a = normals[i.saturating_sub(1)];
            let b = normals[i.min(normals.len() - 1)];
            let d = distance / (1. + a.0 * b.0 + a.1 * b.1);
            (x + d * (a.0 + b.0), y + d * (a.1 + b.1))
        })
        .collect()
}
