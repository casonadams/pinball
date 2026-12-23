//! The rail, sling and flipper share the same running edge as the ball.
use nsh_core::prelude::*;
use pinball_core::{CENTER_X, FLIPPER_RADIUS, Fixture, INLANES, SLING_BACKS};

use super::ink::{Ink, Pos, linear, screen, sphere};

fn stud(ink: &mut Ink, at: Pos, radius: f32) {
    ink.disc((at, radius + 1.), rgb(0x071126));
    ink.disc(
        (at, radius),
        sphere(at, radius, &[0xffffff, 0x9dbbd3, 0x335171]),
    );
    let notch = [(at.0 - 1., at.1 + 0.6), (at.0 + 1., at.1 - 0.6)];
    ink.line(&notch, (0.9, rgb(0x203d59)));
}

pub(super) fn inlanes(ink: &mut Ink) {
    for lane in INLANES {
        let path = lane.map(screen);
        let [top, bend, end] = path;
        let sign = (end.0 - bend.0).signum();
        let diameter = FLIPPER_RADIUS * 2.;
        // The player sees one continuous polished edge, with the short
        // turn tucked under the sling rather than a post at the join.
        ink.line(
            &path.map(|(x, y)| (x, y + 3.)),
            (diameter + 2., rgba(0x020719dd)),
        );
        ink.line(&path, (diameter + 1.8, rgb(0x05142a)));
        ink.line(
            &path,
            (
                diameter,
                linear(
                    top,
                    end,
                    &[0x70869f, 0xd2f7ff, 0x7593b5, 0xf1fbff, 0x5d89a5],
                ),
            ),
        );
        ink.line(&path, (diameter - 2.2, rgb(0x284766)));
        ink.line(&path, (diameter - 4., rgb(0x0a1831)));
        let seam = path.map(|(x, y)| (x, y - 2.4));
        ink.line(&seam, (1.6, rgb(0x64ebdf)));
        ink.line(&path.map(|(x, y)| (x, y + 2.)), (1., rgb(0x4a6788)));
        stud(ink, top, 3.2);
        let angle = (end.1 - bend.1).atan2((end.0 - bend.0).abs());
        ink.local(bend, 0.);
        ink.add(|p| p.scale(sign, 1.).rotate(angle));
        for x in [13., 19., 25.] {
            ink.line(&[(x, 2.5), (x + 2., -1.)], (1.3, rgb(0x70a4c3)));
        }
        ink.restore();
        ink.disc((end, 11.), rgb(0x020b20));
        ink.ring((end, 10.), (1., rgb(0x536f8e)));
    }
}

pub(super) fn sling(ink: &mut Ink, f: &Fixture, guide: bool) {
    let a = screen(f.start);
    let b = screen(f.end);
    let right = a.0 > CENTER_X;
    let c = screen(SLING_BACKS[usize::from(right)]);
    let sign = if right { -1. } else { 1. };
    let edge = if guide { 0xffde67 } else { 0xff577b };
    let triangle = [a, c, b, a];
    ink.line(&triangle.map(|(x, y)| (x, y + 3.)), (7., rgba(0x02061bbf)));
    ink.line(&triangle, (6., rgb(0x061126)));
    ink.line(&triangle, (3.7, rgb(0x8799b7)));
    ink.shape(&triangle, linear(a, b, &[0x421c48, 0x811f48, 0x261939]));
    ink.clip(&triangle);
    ink.glow((c, 40.), 0xff4776be);
    // A pair of swept wings on the translucent cap.
    ink.local(c, 0.);
    ink.add(|p| p.scale(sign, 1.));
    for (offset, light) in [(0., 0xffb596), (9., 0xfc5575), (18., 0xd92f60)] {
        ink.shape(
            &[
                (6. + offset, 0.44 * offset - 6.),
                (9. + offset, 0.44 * offset - 40.),
                (13. + offset, 0.44 * offset - 10.),
                (35. + offset, 0.44 * offset + 7.),
            ],
            rgb(light),
        );
    }
    ink.restore();
    ink.restore();
    ink.line(&[a, c, b], (1.5, rgb(0xed9cb2)));
    let width = f.radius * 2.;
    ink.line(&[a, b], (width + 1., rgb(0x0e1025)));
    ink.line(&[a, b], (width, rgb(0x8e2044)));
    ink.line(&[a, b], (width - 3., rgb(edge)));
    let stripe = [a, b].map(|(x, y)| (x + sign * 1.5, y - 0.6));
    ink.line(&stripe, (1.7, rgb(0xffdac5)));
    for post in [a, b, c] {
        ink.ring((post, 4.8), (1.5, rgb(0x5d2044)));
        stud(ink, post, 3.);
    }
}
