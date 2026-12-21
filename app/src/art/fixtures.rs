use std::f32::consts::TAU;

use nsh_core::prelude::*;
use pinball_core::{
    FIXTURES, Fixture, FixtureKind, Lane, SENSORS, Spot, TableEvent, Target, TargetBank,
};

use super::{
    Lights,
    ink::{Ink, Pos, linear, screen, sphere},
};

pub fn draw(ink: &mut Ink, lights: Lights) {
    for (index, sensor) in SENSORS.iter().enumerate() {
        let lit = lights.sensors & (1 << index) != 0;
        let pos = screen(sensor.center);
        let w = sensor.half_width - 2.;
        let color = match sensor.event {
            TableEvent::Refuel(_) => 0x5bf8a9,
            TableEvent::Spinner(_) => 0xf69765,
            TableEvent::SpaceWarp => 0xf09fef,
            TableEvent::Lane(Lane::Bonus) if lights.bonus => 0xffdb65,
            TableEvent::Lane(Lane::Out(_)) if lights.extra => 0xff7548,
            _ => 0x77bada,
        };
        gate(ink, (pos, w), if lit { 0xffdf7c } else { color });
        if lit {
            arrow(ink, (pos.0, pos.1 + 7.), 0xffdf7c);
        }
    }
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
            FixtureKind::Guide => guide_rail(ink, fixture),
            FixtureKind::Target(target) => switch(ink, fixture, (target, lit, guide)),
        }
    }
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
            Spot::Top => 0xffd447,
            Spot::Middle => 0xff6271,
            Spot::Bottom => 0x70eda1,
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
    ink.line(&[(a.0, a.1 + 3.), (b.0, b.1 + 3.)], (15., rgba(0x030a18eb)));
    ink.line(&[a, b], (14., rgb(0x607fa0)));
    ink.line(&[a, b], (11., rgb(0x1b3858)));
    ink.line(&[a, b], (6., rgb(0x0c1b35)));
    ink.line(&[a, b], (2., rgb(0x3fdaca)));
    for center in [a, b] {
        ink.disc(
            (center, 4.2),
            sphere(center, 4.2, &[0xfaffff, 0x8aa1bc, 0x163052]),
        );
    }
}

fn sling(ink: &mut Ink, f: &Fixture, guide: bool) {
    let a = screen(f.start);
    let b = screen(f.end);
    let sign = if a.0 < 150. { 1. } else { -1. };
    let c = (a.0 - 7. * sign, b.1 + 2.);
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
