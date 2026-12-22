use nsh_core::prelude::*;
use pinball_core::{
    HEIGHT, LANE_EXIT_Y, LAUNCH_RAIL, LAUNCH_X, LEFT_RAIL, SKILL_EXIT_Y, WIDTH, WING,
};

use super::{
    cosmos,
    ink::{Ink, Pos, at, linear, screen, sphere},
};

const FACE: &[Pos] = &[
    (15. - WING, 36.),
    (24. - WING, 20.),
    (45. - WING, 12.),
    (255. + WING, 12.),
    (276. + WING, 20.),
    (285. + WING, 36.),
    (300. + WING, 482.),
    (294. + WING, 500.),
    (6. - WING, 500.),
    (-WING, 482.),
];

pub fn draw(ink: &mut Ink) {
    let mut outline = FACE.to_vec();
    outline.push(FACE[0]);
    let edge = linear(
        (0., 0.),
        (0., HEIGHT),
        &[0x9cb1cf, 0x31486b, 0x586a92, 0x1a2641, 0x7c95b9, 0x283858],
    );
    let inner = linear(
        (-WING, 0.),
        (300. + WING, 0.),
        &[0x6cfbf1, 0x428abe, 0x8c80f4, 0x4683bb, 0x6cfbf1],
    );
    ink.line(&outline, (28., rgb(0x030811)));
    ink.line(&outline, (24., edge));
    ink.line(&outline, (21., rgb(0x111e36)));
    ink.line(&outline, (16., inner));
    ink.line(&outline, (13., rgb(0x081326)));
    ink.line(&outline, (6., rgb(0x455879)));
    ink.clip(FACE);
    bed(ink);
    side_rails(ink);
    apron(ink);
    launcher(ink);
    ink.restore();
    edging(ink);
}

fn bed(ink: &mut Ink) {
    let gradient = linear(
        (100., 0.),
        (190., 486.),
        &[0x0c1e3b, 0x123459, 0x0d1737, 0x14183c, 0x0c2342, 0x09132a],
    );
    ink.shape(FACE, gradient);
    ink.glow(((120., 160.), 147.), 0x6840b16b);
    ink.glow(((260., 290.), 148.), 0x0a98ad55);
    ink.glow(((7., 96.), 104.), 0x0de4ff50);
    for r in [52., 56., 74., 98., 102., 144., 149.] {
        ink.ring(((146., 340.), r), (0.6, rgba(0x76b4ea3d)));
    }
    for (at, direction) in [((23., 216.), 1.), ((256., 110.), -1.)] {
        ink.local(at, 0.);
        ink.add(|p| p.scale(direction, 1.));
        for n in 0..4 {
            let s = n as f32 * 5.;
            ink.line(
                &[(s, -52.), (s, 0.), (s + 50., 68.), (s + 50., 119.)],
                (0.7, rgba(0x66cefa45)),
            );
            ink.disc(((s + 50., 119.), 1.3), rgb(0x4c799d));
        }
        ink.restore();
    }
    ink.local((-WING, 0.), 0.);
    cosmos::stars(ink, (WIDTH, 475.), 260);
    ink.restore();
    cosmos::planet(ink, screen((92., 57.)), 20.);
    ink.spark(((121., 70.), 4.), 0xffde97);
    ink.spark(((186., 253.), 3.8), 0xa1e9ff);
    ink.spark(((26., 299.), 3.7), 0xffeedd);
    ink.spark(((223., 305.), 3.1), 0xc0f7ff);
    // The printed flight path curves behind the center well.
    ink.add(|p| {
        p.save()
            .begin_path()
            .move_to(48., 434.)
            .bezier_curve_to(at((92., 238.)), at((252., 388.)), at((214., 441.)))
            .line_dash(&[px(2.), px(4.)])
            .line_width(1.)
            .stroke_color(rgba(0xb6e1ef55))
            .stroke()
            .restore()
    });
    spacecraft(ink);
}

fn spacecraft(ink: &mut Ink) {
    ink.local((147., 388.), 0.);
    ink.glow(((0., 5.), 52.), 0x117eaf9a);
    // Swept wings and twin engine exhausts.
    for sign in [-1., 1.] {
        ink.add(|p| p.save().scale(sign, 1.));
        ink.shape(
            &[
                (0., -26.),
                (14., -8.),
                (27., 5.),
                (40., 11.),
                (47., 21.),
                (8., 15.),
                (0., 23.),
            ],
            rgb(0x081734),
        );
        ink.shape(
            &[(4., -13.), (16., 1.), (37., 11.), (41., 17.), (8., 10.)],
            linear((0., -10.), (29., 20.), &[0xb6e3fc, 0x5398c8, 0x255184]),
        );
        ink.shape(&[(11., 1.), (25., 9.), (13., 6.)], rgb(0x142f5f));
        ink.line(&[(35., 11.), (41., 17.)], (2., rgb(0xf5875e)));
        ink.line(&[(12., 11.), (12., -8.)], (3., rgb(0x183557)));
        ink.line(&[(12., -8.), (12., 0.)], (1., rgb(0xbff4ff)));
        ink.glow(((11., 15.), 9.), 0x2cdbffdc);
        ink.shape(&[(9., 12.), (14., 12.), (11., 25.)], rgba(0x5deeffaa));
        ink.line(&[(10., 12.), (13., 12.)], (2., rgb(0xecffff)));
        ink.restore();
    }
    ink.shape(
        &[
            (0., -29.),
            (8., -3.),
            (7., 13.),
            (0., 19.),
            (-7., 13.),
            (-8., -3.),
        ],
        linear(
            (-8., 0.),
            (8., 0.),
            &[0x39638a, 0xdbfaff, 0x6bb0d9, 0x1c3a70],
        ),
    );
    ink.shape(
        &[(0., -14.), (4., 0.), (2., 6.), (-2., 6.), (-4., 0.)],
        rgb(0x08314c),
    );
    ink.line(&[(-1.2, -5.), (-2., 0.)], (1.5, rgb(0x54f7f5)));
    ink.restore();
}

fn side_rails(ink: &mut Ink) {
    let [top, toe] = LEFT_RAIL.map(screen);
    let bank = [top, toe, screen((0., 429.))];
    let guard = [screen((300., 32.)), screen(LAUNCH_RAIL[0])];
    for wall in [&bank[..], &guard[..]] {
        ink.line(wall, (5., rgb(0x040d23)));
        ink.line(wall, (3., rgb(0x536f96)));
        ink.line(wall, (0.85, rgb(0xcee5ff)));
    }
    for center in [toe, guard[0], guard[1]] {
        ink.disc((center, 3.9), rgb(0x06132a));
        ink.disc(
            (center, 2.9),
            sphere(center, 2.9, &[0xeef6ff, 0x5978a4, 0x223959]),
        );
    }
    for x in METERS {
        let spine = [screen((x, 302.)), screen((x, 423.))];
        ink.line(&spine, (13., rgb(0x070f24)));
        ink.line(&spine, (11., rgb(0x132b4a)));
    }
    power(ink, 1., 0x40628c);
}

const METERS: [f32; 2] = [-WING / 2., LAUNCH_RAIL[0].0 + WING / 2.];

// Both strips stay visible while a thumb covers the pad or the plunger.
pub(super) fn power(ink: &mut Ink, charge: f32, color: u32) {
    let bars = (charge * 12.).ceil() as u32;
    for x in METERS {
        for i in 0..bars {
            let (x, y) = screen((x, 418. - i as f32 * 10.));
            ink.line(&[(x - 2.6, y + 1.), (x + 2.6, y - 1.)], (2.4, rgb(color)));
        }
    }
}

fn launcher(ink: &mut Ink) {
    let foot = screen((LAUNCH_X, HEIGHT));
    let head = screen((LAUNCH_X, LANE_EXIT_Y));
    ink.line(&[head, foot], (25., rgba(0x030915c9)));
    ink.line(&[head, foot], (18., rgb(0x183357)));
    ink.line(&[head, foot], (12., rgb(0x10203a)));
    let wall = LAUNCH_RAIL[1].0;
    let outer = LAUNCH_X + (LAUNCH_X - wall);
    let gate = |y| screen((wall, y));
    let top = screen(LAUNCH_RAIL[0]);
    for rail in [
        [top, screen(LAUNCH_RAIL[1])],
        [gate(LANE_EXIT_Y), gate(SKILL_EXIT_Y - 10.)],
        [gate(SKILL_EXIT_Y + 4.), screen(LAUNCH_RAIL[2])],
        [screen((outer, LANE_EXIT_Y - 13.)), screen((outer, HEIGHT))],
    ] {
        ink.line(&rail, (3.6, rgb(0x040d23)));
        ink.line(&rail, (2.6, rgb(0x6880a2)));
        ink.line(&rail, (0.8, rgb(0xcbe6fe)));
    }
    for y in [LANE_EXIT_Y - 1., SKILL_EXIT_Y + 4.] {
        let (x, y) = gate(y);
        let angle = if y < 200. { -0.64 } else { -1.6 };
        let hinge = (x, y);
        ink.local(hinge, angle);
        let bar = [(0., 0.), (13., 0.)];
        ink.line(&bar, (3.8, rgb(0x122342)));
        ink.line(&bar, (2., rgb(0xffb753)));
        ink.line(&[(4., -0.65), (12., -0.65)], (0.6, rgb(0xffefc5)));
        ink.disc(
            ((0., 0.), 2.6),
            sphere((0., 0.), 2.6, &[0xffffff, 0xc09252, 0x4e3958]),
        );
        ink.restore();
    }
    let (x, y) = screen((LAUNCH_X, SKILL_EXIT_Y - 3.));
    ink.line(
        &[(x + 2., y - 4.), (x - 3., y), (x + 2., y + 4.)],
        (2., rgb(0xffba67)),
    );
    for y in [365., 380., 395.] {
        let (x, y) = screen((LAUNCH_X, y));
        ink.line(
            &[(x - 4., y + 4.), (x, y), (x + 4., y + 4.)],
            (2.5, rgb(0x4bdcdf)),
        );
    }
    ink.local(screen((LAUNCH_X, 325.)), 1.54);
    ink.word(("L A U N C H", (0., 2.5)), (7, 0xa1daec));
    ink.restore();
    for i in 0..4 {
        let y = 486. + 4. * i as f32;
        let (x, _) = screen((LAUNCH_X, y));
        ink.line(
            &[(x - 6., y + 1.5), (x + 6., y - 1.5)],
            (2.4, rgb(0x708eac)),
        );
        ink.line(&[(x - 6., y), (x + 6., y - 2.)], (0.8, rgb(0xceecff)));
    }
}

fn apron(ink: &mut Ink) {
    for sign in [1., -1.] {
        ink.local((150., 0.), 0.);
        ink.add(|p| p.scale(sign, 1.));
        let edge = [
            (-146. - WING, 425.),
            (-74., 458.),
            (-31., 470.),
            (-21., 500.),
            (-146. - WING, 500.),
        ];
        ink.shape(
            &edge,
            linear((0., 444.), (0., 500.), &[0x314969, 0x121e35, 0x0f1930]),
        );
        ink.line(&edge[..4], (1.6, rgb(0x627b9e)));
        let bevel = [(-141. - WING, 434.), (-78., 462.), (-43., 470.)];
        ink.line(&bevel, (1.5, rgb(0x132844)));
        ink.line(&bevel, (0.65, rgb(0x5e8bad)));
        for x in [-134., -129., -124.] {
            ink.line(&[(x, 491.), (x + 3., 487.)], (1.6, rgb(0x47c4ce)));
        }
        ink.restore();
    }
    for i in 0..3 {
        let y = 471. + 7. * i as f32;
        ink.line(
            &[(143., y), (150., y + 2.7), (157., y)],
            (1.8, rgb(0x3a577a)),
        );
    }
}

fn edging(ink: &mut Ink) {
    for sign in [1., -1.] {
        ink.local((150., 0.), 0.);
        ink.add(|p| p.scale(sign, 1.));
        for y in [50., 138., 235., 324., 430., 480.] {
            let x = -141. - WING - y * 0.03;
            ink.disc(((x, y), 3.5), rgb(0x091021));
            ink.disc(
                ((x, y), 2.6),
                sphere((x, y), 2.6, &[0xbacee9, 0x61748e, 0x27354a]),
            );
            ink.line(
                &[(x - 1.2, y + 1.), (x + 1.2, y - 1.)],
                (0.9, rgb(0x17243e)),
            );
        }
        for y in [72., 168., 264., 360.] {
            let x = -141. - WING - y * 0.03;
            ink.line(&[(x, y), (x - 1., y + 34.)], (2.1, rgb(0x60fce1)));
        }
        ink.restore();
    }
    ink.line(&[(63. - WING, 6.), (238. + WING, 6.)], (1.5, rgb(0x60fce1)));
}
