use nsh_core::{canvas::CanvasTextAlign, prelude::*};
use pinball_core::{SHOT_PATHS, Shot, ShotPath};

use super::{
    Lights,
    fixtures::arrow,
    ink::{Ink, Pos, linear, screen, sphere},
};

pub fn draw(ink: &mut Ink, lights: Lights) {
    for path in SHOT_PATHS.iter().rev() {
        let shot = path.shot;
        let center = screen(path.mouth);
        let color = tint(shot);
        if path.deck.is_empty() {
            pocket(ink, path, color);
        } else {
            bridge(ink, path, color);
        }
        let radius = path.radius;
        let guide = lights.paths & (1 << shot as u8) != 0;
        if guide || lights.destination == Some(shot) {
            let gold = if guide { 0xffda68 } else { 0x53faff };
            ink.ring((center, radius + 3.), (1.6, rgb(gold)));
            arrow(ink, (center.0, center.1 + radius + 6.), gold);
        }
        if (shot == Shot::LaunchRamp && lights.ramp) || (shot == Shot::Hyperspace && lights.hyper) {
            let distance = radius + if guide { 6. } else { 3. };
            ink.ring((center, distance), (1.5, rgb(0x8bfa9a)));
        }
    }
}

fn tint(shot: Shot) -> u32 {
    match shot {
        Shot::LaunchRamp => 0x41dfff,
        Shot::Hyperspace => 0xc68aff,
        Shot::BlackHole => 0x81adea,
        Shot::YellowWormhole => 0xffce49,
        Shot::RedWormhole => 0xff5c7a,
        Shot::GreenWormhole => 0x55f998,
        Shot::GravityWell => 0x68a5d4,
    }
}

fn pocket(ink: &mut Ink, path: &ShotPath, color: u32) {
    let center = screen(path.mouth);
    let (x, y) = center;
    let r = path.radius;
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
            ink.word(("W E L L", (x, y - 17.)), (6, 0xb5d3f4));
        }
        Shot::BlackHole => {
            ink.local(center, -0.35);
            ink.line(
                &[(-17., -1.), (-9., 0.), (0., 2.), (9., 0.), (17., -1.)],
                (1.1, rgb(0x7dcef9)),
            );
            ink.restore();
        }
        _ => {
            let name = match path.shot {
                Shot::YellowWormhole => "1",
                Shot::RedWormhole => "2",
                _ => "3",
            };
            ink.word((name, (x, y + 2.8)), (8, color));
        }
    }
}

fn bridge(ink: &mut Ink, path: &ShotPath, color: u32) {
    let start = screen(path.mouth);
    let points: Vec<_> = std::iter::once(start)
        .chain(path.deck.iter().copied().map(screen))
        .collect();
    ink.add(|p| p.save().translate(1., 4.));
    ink.line(&points, (20., rgba(0x0207183c)));
    ink.restore();
    ink.line(&points, (17., rgba((color << 8) | 0x22)));

    for sign in [-1., 1.] {
        let edge = offset(&points, 8.6 * sign);
        ink.line(&edge, (4., rgb(0x0b162b)));
        ink.line(&edge, (2.65, rgb(color)));
        ink.line(&edge, (0.7, rgb(0xcaecff)));
        for &p in &edge[1..] {
            ink.disc((p, 2.5), rgb(0x162642));
            ink.disc((p, 1.65), rgb(0x9bb4da));
            ink.disc((p, 0.8), rgb(0x233863));
        }
    }
    for edge in points.windows(2) {
        let ((x, y), (ex, ey)) = (edge[0], edge[1]);
        let angle = (ex - x).atan2(y - ey);
        ink.local(((x + ex) * 0.5, (y + ey) * 0.5), angle);
        for y in [-4., 1.] {
            arrow(ink, (0., y), color);
        }
        ink.restore();
    }
    let name = if path.shot == Shot::LaunchRamp {
        "RAMP"
    } else {
        "HYPER"
    };
    entrance(ink, start, (name, color));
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
