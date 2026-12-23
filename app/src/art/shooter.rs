//! The shooter lane is on the bed. Project each rail and switch before
//! drawing so the turn narrows towards the back just like the ball path.
use nsh_core::prelude::*;
use pinball_core::{
    HEIGHT, LAUNCH_BEND, LAUNCH_RAIL, LAUNCH_X, SKILL_EXIT_Y, SKILL_SWITCHES, launch_lip,
};

use super::ink::{Ink, Pos, screen, sphere};

const GAP: (f32, f32) = (SKILL_EXIT_Y - 17., SKILL_EXIT_Y + 19.);

fn rail(ink: &mut Ink, points: &[Pos]) {
    ink.line(points, (4.6, rgb(0x040d23)));
    ink.line(points, (3.0, rgb(0x597ca1)));
    ink.line(points, (1., rgb(0xcbe6fe)));
}

fn arch(x: f32, bottom: f32) -> Vec<Pos> {
    let (cx, cy) = LAUNCH_BEND;
    let radius = x - cx;
    let sweep = ((LAUNCH_RAIL[0].0 - cx) / radius).acos();
    let mut points = Vec::with_capacity(22);
    for i in (0..=20).rev() {
        let (s, c) = (sweep * i as f32 / 20.).sin_cos();
        points.push(screen((cx + radius * c, cy - radius * s)));
    }
    points.push(screen((x, bottom)));
    points
}

pub(super) fn draw(ink: &mut Ink) {
    let wall = LAUNCH_RAIL[1].0;
    let outer = LAUNCH_X + (LAUNCH_X - wall);
    let lane = arch(LAUNCH_X, HEIGHT);
    ink.line(&lane, (25., rgba(0x030915c9)));
    ink.line(&lane, (18., rgb(0x18395c)));
    ink.line(&lane, (12., rgb(0x10203a)));
    rail(ink, &arch(wall, GAP.0));
    rail(ink, &[screen((wall, GAP.1)), screen(LAUNCH_RAIL[2])]);
    let outside = arch(outer, HEIGHT);
    rail(ink, &outside);
    rail(ink, &[screen(LAUNCH_RAIL[0]), outside[0]]);
    let (cx, cy) = LAUNCH_BEND;
    for angle in [0.27_f32, 0.4, 1.02] {
        let (s, c) = angle.sin_cos();
        let r = LAUNCH_X - cx;
        ink.local(screen((cx + r * c, cy - r * s)), -angle);
        ink.line(&[(-3.6, 2.), (0., -1.), (3.6, 2.)], (1.6, rgb(0x59c4d8)));
        ink.restore();
    }
    let (x, y) = screen((LAUNCH_X, SKILL_EXIT_Y - 3.));
    ink.line(
        &[(x + 2., y - 4.), (x - 3., y), (x + 2., y + 4.)],
        (2., rgb(0xffba67)),
    );
    for y in [455., 470., 485.] {
        let (x, y) = screen((LAUNCH_X, y));
        ink.line(
            &[(x - 4., y + 4.), (x, y), (x + 4., y + 4.)],
            (2.5, rgb(0x4bdcdf)),
        );
    }
    ink.local(screen((LAUNCH_X, 415.)), 1.54);
    ink.word(("L A U N C H", (0., 2.5)), (7, 0xa1daec));
    ink.restore();
    for i in 0..4 {
        let y = 576. + 4. * i as f32;
        let (x, _) = screen((LAUNCH_X, y));
        ink.line(
            &[(x - 6., y + 1.5), (x + 6., y - 1.5)],
            (2.4, rgb(0x708eac)),
        );
        ink.line(&[(x - 6., y), (x + 6., y - 2.)], (0.8, rgb(0xceecff)));
    }
}

fn flap(ink: &mut Ink, (pivot, length): (Pos, f32), open: f32) {
    ink.local(pivot, open * std::f32::consts::FRAC_PI_2);
    let bar = [(0., 0.), (0., length)];
    ink.line(&bar, (4., rgb(0x07152f)));
    ink.line(&bar, (2.2, rgb(0xffb753)));
    ink.line(&[(0.6, 3.), (0.6, length - 1.)], (0.65, rgb(0xffefc5)));
    ink.disc(((0., 0.), 3.4), rgb(0x091429));
    ink.disc(
        ((0., 0.), 2.6),
        sphere((0., 0.), 2.6, &[0xffffff, 0xc09252, 0x4e3958]),
    );
    ink.restore();
}

pub(super) fn indicators(ink: &mut Ink, lit: usize, [high, low]: [f32; 2]) {
    let (cx, cy) = LAUNCH_BEND;
    let wall = LAUNCH_RAIL[1].0;
    let hinge = LAUNCH_RAIL[0];
    flap(ink, (screen(hinge), launch_lip().1 - hinge.1), high);
    flap(ink, (screen((wall, GAP.0)), GAP.1 - GAP.0), low);
    for (i, y) in SKILL_SWITCHES.into_iter().enumerate() {
        let r = LAUNCH_X - cx;
        let dy = (y - cy).min(0.);
        let dx = (r * r - dy * dy).sqrt();
        let mark = |offset: f32| screen((cx + dx + offset * dx / r, y + offset * dy / r));
        let ends = [mark(-4.5), mark(4.5)];
        ink.line(&ends, (4.5, rgb(0x06152a)));
        ink.line(&ends, (2.8, rgb(if i < lit { 0xffca4c } else { 0x567da1 })));
    }
}
