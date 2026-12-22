use std::f32::consts::TAU;

use nsh_core::prelude::*;
use pinball_core::{
    FIXTURES, Fixture, FixtureKind, Lane, SENSORS, SLING_BACKS, Spot, TableEvent, Target,
    TargetBank,
};

use super::{
    Lights,
    ink::{Ink, Pos, linear, screen, sphere},
    rails,
};

pub fn draw(ink: &mut Ink, lights: Lights) {
    for guide in FIXTURES
        .iter()
        .filter(|f| matches!(f.kind, FixtureKind::Guide))
    {
        guide_rail(ink, guide);
    }
    switches(ink, lights);
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let lit = lights.lit & (1 << index) != 0;
        let guide = lights.fixtures & (1 << index) != 0;
        let center = screen(fixture.start);
        let kind = fixture.kind;
        match kind {
            FixtureKind::LaunchBumper | FixtureKind::Bumper | FixtureKind::Satellite => {
                let level = if matches!(kind, FixtureKind::LaunchBumper) {
                    lights.launch
                } else {
                    lights.attack
                };
                if guide {
                    ink.glow((center, 27.), 0xffb13299);
                    ink.ring((center, fixture.radius + 4.), (1.7, rgb(0xffda64)));
                }
                bumper(ink, fixture, level);
            }
            FixtureKind::Slingshot => sling(ink, fixture, guide),
            FixtureKind::Guide => {}
            FixtureKind::Target(_) if lights.down & (1 << index) != 0 => lowered(ink, fixture),
            FixtureKind::Target(target) => switch(ink, fixture, (target, lit, guide)),
        }
    }
}

fn switches(ink: &mut Ink, lights: Lights) {
    for (index, sensor) in SENSORS.iter().enumerate() {
        let guide = lights.sensors & (1 << index) != 0;
        let lit = lights.lanes & (1 << index) != 0;
        let pos = screen(sensor.center);
        let w = sensor.half_width - 2.;
        let color = match sensor.event {
            TableEvent::Reentry(_) | TableEvent::Lane(Lane::Launch(_)) => {
                rollover(ink, (pos, w), (lit, guide));
                continue;
            }
            TableEvent::Lane(Lane::Out(_)) => {
                kickback(ink, pos, (lit, lights.extra));
                if guide {
                    arrow(ink, (pos.0, pos.1 + 6.), 0xffdf7c);
                }
                continue;
            }
            TableEvent::Refuel(_) => {
                gate(ink, (pos, w), 0x5eb89c);
                continue;
            }
            TableEvent::Spinner(_) => {
                flag(ink, pos, w);
                if guide {
                    arrow(ink, (pos.0, pos.1 + 9.), 0xffdf7c);
                }
                continue;
            }
            TableEvent::SpaceWarp => {
                space_warp(ink, pos, w);
                if guide {
                    arrow(ink, (pos.0, pos.1 + 10.), 0xffdf7c);
                }
                continue;
            }
            TableEvent::Lane(Lane::Bonus) if lit => {
                ink.glow((pos, 19.), 0xffcb34b0);
                ink.word(("BONUS", (pos.0, pos.1 - 5.)), (6, 0xffed96));
                0xffdb65
            }
            _ => 0x77bada,
        };
        gate(ink, (pos, w), color);
        if guide {
            arrow(ink, (pos.0, pos.1 + 7.), 0xffdf7c);
        }
    }
}

fn flag(ink: &mut Ink, (x, y): Pos, half: f32) {
    gate(ink, ((x, y), half), 0xf69765);
    ink.local((x, y), 0.);
    let cloth = [
        (-4., -4.5),
        (5.5, -3.5),
        (3., 0.),
        (5.5, 3.5),
        (-4., 4.),
        (-4., -4.5),
    ];
    ink.line(&cloth, (2.6, rgb(0x090f25)));
    ink.shape(&cloth, linear((0., -4.), (0., 4.), &[0xffdfa3, 0xfb804b]));
    ink.line(&[(-4., -5.), (-4., 5.)], (1.5, rgb(0xffedcb)));
    ink.line(&[(-1.5, -2.5), (-1.5, 2.)], (1.6, rgb(0x7d382f)));
    ink.restore();
}

fn space_warp(ink: &mut Ink, center: Pos, half: f32) {
    gate(ink, (center, half), 0xf09fef);
    ink.disc((center, 7.3), rgb(0x130f33));
    ink.ring((center, 5.9), (1.3, rgb(0xd999ee)));
    ink.local(center, 0.);
    let star = [
        (0., -4.7),
        (1.4, -1.4),
        (4.7, 0.),
        (1.4, 1.4),
        (0., 4.7),
        (-1.4, 1.4),
        (-4.7, 0.),
        (-1.4, -1.4),
    ];
    ink.shape(&star, rgb(0xffdcfb));
    ink.restore();
}

fn rollover(ink: &mut Ink, ((x, y), width): (Pos, f32), (lit, guide): (bool, bool)) {
    let color = if lit { 0x60ffe1 } else { 0x7a9cbe };
    let bed = [(x - width, y), (x + width, y)];
    ink.line(&bed, (6.2, rgb(0x070f25)));
    ink.line(&bed, (3.9, rgb(0x28425f)));
    ink.line(&bed, (1.3, rgb(color)));
    let c = (x, y);
    ink.disc((c, 5.6), rgb(0x07162b));
    ink.ring((c, 4.5), (1.25, rgb(color)));
    if lit {
        ink.glow((c, 17.), 0x2fffdac0);
        ink.disc((c, 3.4), sphere(c, 3.4, &[0xffffff, 0x8affea, 0x14cba4]));
        ink.line(
            &[(x - 2., y), (x - 0.4, y + 1.5), (x + 2.2, y - 1.5)],
            (1.2, rgb(0x044659)),
        );
    }
    if guide {
        arrow(ink, (x, y + 7.8), 0xffdf7c);
        arrow(ink, (x, y + 11.4), 0xffdf7c);
    }
}

fn kickback(ink: &mut Ink, (x, y): Pos, (lit, extra): (bool, bool)) {
    let accent = if extra {
        0xffbc56
    } else if lit {
        0x67f5bf
    } else {
        0x587394
    };
    let center = (x, y - 15.);
    ink.line(&[(x, y - 24.), (x, y - 7.)], (14., rgb(0x051326)));
    let glass = linear(
        (x - 5., y - 14.),
        (x + 5., y - 14.),
        &[0x142744, 0x1a3d5a, 0x152f45],
    );
    ink.line(&[(x, y - 24.), (x, y - 7.)], (12., glass));
    if extra {
        ink.word(("+", (x, y - 17.)), (12, accent));
        ink.disc(
            ((x, y - 10.), 3.5),
            sphere((x, y - 10.), 3.5, &[0xffffff, 0xffce83, 0xed703a]),
        );
    } else if lit {
        ink.glow((center, 16.), 0x18ffad6a);
        for dy in [-22., -16., -10.] {
            arrow(ink, (x, y + dy), accent);
        }
    } else {
        ink.line(
            &[(x - 2.8, y - 18.), (x + 2.8, y - 12.)],
            (1.65, rgb(accent)),
        );
        ink.line(
            &[(x - 2.8, y - 12.), (x + 2.8, y - 18.)],
            (1.65, rgb(accent)),
        );
    }
    gate(ink, ((x, y), 7.5), accent);
}
fn gate(ink: &mut Ink, ((x, y), half): (Pos, f32), color: u32) {
    let line = [(x - half, y), (x + half, y)];
    ink.line(&line, (5.5, rgb(0x050e20)));
    ink.line(&line, (3.2, rgb(0x203654)));
    ink.line(&line, (1.6, rgb(color)));
    ink.line(&[(x - half, y - 0.6), (x, y - 0.6)], (0.65, rgb(0xf4ffff)));
}

pub fn arrow(ink: &mut Ink, (x, y): Pos, color: u32) {
    ink.line(
        &[(x - 3., y + 2.), (x, y), (x + 3., y + 2.)],
        (1.4, rgb(color)),
    );
}

fn lowered(ink: &mut Ink, f: &Fixture) {
    // A narrow, recessed slot shows where the ball can now roll through.
    let a = screen(f.start);
    let b = screen(f.end);
    ink.line(&[a, b], (4.8, rgb(0x365273)));
    ink.line(&[a, b], (3.3, rgb(0x030d20)));
    let (x, y) = ((a.0 + b.0) / 2., (a.1 + b.1) / 2.);
    ink.line(
        &[(x - 2.4, y), (x - 0.6, y + 1.75), (x + 2.5, y - 1.65)],
        (1.15, rgb(0x74ecd6)),
    );
}

fn switch(ink: &mut Ink, f: &Fixture, (target, lit, guide): (Target, bool, bool)) {
    use TargetBank::*;
    let color = match target.bank {
        Mission => 0xff8a35,
        Fuel => 0x4df5a4,
        Booster => 0xff588b,
        Multiplier => 0x79bfff,
        Medal => 0xfac258,
        LeftHazard | RightHazard => 0xf57476,
        Destination => match target.spot {
            Spot::Top => rails::YELLOW,
            Spot::Middle => rails::RED,
            Spot::Bottom => rails::GREEN,
        },
    };
    let a = screen(f.start);
    let b = screen(f.end);
    let d = (b.0 - a.0, b.1 - a.1);
    let extent = d.0.hypot(d.1) * 0.5;
    ink.local(((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5), d.1.atan2(d.0));
    let face = [(-extent, 0.), (extent, 0.)];
    if guide {
        ink.glow(((0., 0.), 17.), 0xffc04280);
    }
    ink.line(&[(-extent, 1.5), (extent, 1.5)], (10.5, rgba(0x020717cf)));
    ink.line(&face, (9., rgb(0x07162c)));
    ink.line(&face, (7.3, rgb(0x506786)));
    ink.line(&face, (6., rgb(if lit { 0x253750 } else { color })));
    ink.line(&[(-extent, -1.6), (extent, -1.6)], (1.25, rgba(0xffffffe0)));
    if guide {
        ink.shape(&[(-3., 7.), (0., 4.), (3., 7.)], rgb(0xffde6d));
    }
    if lit {
        ink.disc(((0., 0.), 2.5), rgb(0xffdf7c));
        ink.glow(((0., 0.), 10.), 0xffc1449a);
    }
    ink.restore();
}

fn bumper(ink: &mut Ink, f: &Fixture, level: u8) {
    let (x, y) = screen(f.start);
    let r = f.radius;
    let primary = match f.kind {
        FixtureKind::LaunchBumper => 0x67ebfe,
        FixtureKind::Satellite => 0xbba1ff,
        _ => 0xff9b49,
    };
    let face = [primary, 0x66fad6, 0xff60ae, 0xffe76c][level as usize];
    ink.glow(((x, y), r * 2.05), (face << 8) | 0x77);
    ink.disc(((x, y + 3.5), r + 1.5), rgba(0x020717dc));
    ink.disc(
        ((x, y + 1.), r + 1.),
        linear(
            (x - r, y - r),
            (x + r, y + r),
            &[0xc8eafa, 0x677b96, 0x142745, 0x9cc2d9, 0x102640],
        ),
    );
    ink.disc(((x, y), r - 0.5), rgb(0x07132a));
    ink.ring(((x, y), r - 2.), (1.65, rgb(face)));
    ink.disc(
        ((x, y - 1.), r * 0.65),
        sphere((x, y - 1.), r * 0.65, &[0xfffaeb, face, face, 0x8a5065]),
    );
    ink.ring(((x, y - 1.), r * 0.56), (0.7, rgba(0xfffeedce)));
    for i in 0..6 {
        let angle = i as f32 * TAU / 6.;
        let (dx, dy) = (angle.cos() * r, angle.sin() * r);
        ink.line(
            &[(x + dx * 0.64, y + dy * 0.64), (x + dx * 0.9, y + dy * 0.9)],
            (1.6, rgb(0x153552)),
        );
    }
    ink.spark(((x, y - 1.), 4.), 0xffffec);
}

fn guide_rail(ink: &mut Ink, f: &Fixture) {
    let a = screen(f.start);
    let b = screen(f.end);
    let width = f.radius * 2.;
    ink.line(
        &[(a.0, a.1 + 2.5), (b.0, b.1 + 2.5)],
        (width + 2., rgba(0x020816de)),
    );
    ink.line(&[a, b], (width + 1., rgb(0x061226)));
    ink.line(
        &[a, b],
        (
            width,
            linear(
                (a.0 - f.radius, a.1),
                (a.0 + f.radius, a.1),
                &[0x627697, 0xb0dded, 0x4f7195],
            ),
        ),
    );
    ink.line(&[a, b], (width * 0.79, rgb(0x17314f)));
    ink.line(&[a, b], (width * 0.48, rgb(0x0c1b35)));
    ink.line(&[a, b], (1.65, rgb(0x3fdaca)));
    let r = 0.68 * f.radius;
    for center in [a, b] {
        ink.disc(
            (center, r),
            sphere(center, r, &[0xfaffff, 0x8aa1bc, 0x163052]),
        );
    }
}

fn sling(ink: &mut Ink, f: &Fixture, guide: bool) {
    let a = screen(f.start);
    let b = screen(f.end);
    let sign = if a.0 < pinball_core::CENTER_X {
        1.
    } else {
        -1.
    };
    let c = screen(SLING_BACKS[usize::from(sign < 0.)]);
    let color = if guide { 0xffde67 } else { 0xff6589 };
    ink.glow((b, 24.), 0xff3e6838);
    ink.shape(&[a, b, c], linear(a, c, &[0x4c1a42, 0x9a3357, 0x301a40]));
    ink.line(&[a, c, b], (4., rgb(0x273352)));
    ink.line(&[a, c, b], (1.2, rgb(0xc283a8)));
    ink.line(&[a, b], (13., rgb(0x0c1129)));
    ink.line(&[a, b], (10.3, rgb(0x9b315b)));
    ink.line(&[a, b], (7.8, rgb(color)));
    ink.line(&[a, b], (2., rgb(0xffd5c4)));
    for i in 0..4 {
        let y = c.1 - 6. - i as f32 * 5.;
        ink.line(
            &[
                (c.0 + 5. * sign, y),
                (c.0 + (18. - i as f32 * 3.5) * sign, y),
            ],
            (1.25, rgb(0xf57295)),
        );
    }
    for p in [a, b, c] {
        ink.disc((p, 4.5), rgb(0x131e37));
        ink.disc((p, 3.), sphere(p, 3., &[0xffffff, 0x7c9fb9, 0x3c4869]));
    }
}
