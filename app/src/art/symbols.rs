use super::ink::{Ink, sphere};
use nsh_core::prelude::*;

#[derive(Clone, Copy)]
pub enum Icon {
    Trophy,
    Pause,
    Play,
    Speaker,
    Muted,
    Guide,
    Keys,
    Aim,
    Bolt,
    Arrow,
    Back,
    Medal,
    Menu,
    Rocket,
}

pub fn icon(kind: Icon, color: u32) -> impl IntoElement {
    canvas(move || {
        let mut ink = Ink::new();
        let c = rgb(color);
        match kind {
            Icon::Trophy => trophy(&mut ink, color),
            Icon::Pause => {
                for x in [7., 13.] {
                    ink.line(&[(x, 4.5), (x, 15.5)], (3., c));
                }
            }
            Icon::Play => ink.shape(&[(5., 2.5), (17., 10.), (5., 17.5)], c),
            Icon::Speaker | Icon::Muted => speaker(&mut ink, color, kind),
            Icon::Guide => {
                ink.ring(((10., 10.), 8.), (1.7, c));
                ink.add(|p| {
                    p.begin_path()
                        .arc(10., 8., 2.5, 3.25, 7.36)
                        .line_to(10., 11.)
                        .line_to(10., 12.)
                        .line_width(1.7)
                        .stroke_color(c)
                        .stroke()
                });
                ink.disc(((10., 15.), 1.), c);
            }
            Icon::Keys => {
                ink.line(
                    &[(2., 4.), (18., 4.), (18., 16.), (2., 16.), (2., 4.)],
                    (1.6, c),
                );
                for x in [5.5, 8.5, 11.5, 14.5] {
                    for y in [7., 10.] {
                        ink.disc(((x, y), 0.8), c);
                    }
                }
                ink.line(&[(7., 13.), (13., 13.)], (1.4, c));
            }
            Icon::Aim => {
                ink.ring(((10., 10.), 6.8), (1.5, c));
                ink.disc(((10., 10.), 2.1), c);
                for _ in 0..4 {
                    ink.line(&[(10., 1.), (10., 5.)], (1.7, c));
                    ink.add(|p| {
                        p.translate(10., 10.)
                            .rotate(std::f32::consts::FRAC_PI_2)
                            .translate(-10., -10.)
                    });
                }
            }
            Icon::Bolt => ink.shape(
                &[
                    (11., 0.8),
                    (3., 11.),
                    (9., 11.),
                    (8., 19.2),
                    (17., 8.),
                    (11., 8.),
                ],
                c,
            ),
            Icon::Arrow => ink.line(&[(8., 5.), (13., 10.), (8., 15.)], (1.8, c)),
            Icon::Back => ink.line(&[(13., 4.), (7., 10.), (13., 16.)], (2., c)),
            Icon::Medal => {
                for y in [3., 8., 13.] {
                    ink.line(&[(3., y), (10., y + 3.8), (17., y)], (2., c));
                }
            }
            Icon::Menu => {
                for y in [5., 10., 15.] {
                    ink.line(&[(3., y), (17., y)], (1.8, c));
                }
            }
            Icon::Rocket => rocket(&mut ink, color),
        }
        ink.0
    })
    .w(px(20.))
    .h(px(20.))
    .flex_shrink(0.)
    .pointer_events(PointerEvents::None)
}

pub fn balls(remaining: impl Fn() -> u8 + 'static) -> impl IntoElement {
    canvas(move || {
        let mut ink = Ink::new();
        for i in 0..3 {
            let pos = (9. + i as f32 * 22., 10.);
            if i < remaining() {
                ink.disc(
                    (pos, 7.),
                    sphere(pos, 7., &[0xffffff, 0xcdf9f5, 0x76c5d1, 0x276694]),
                );
                ink.ring((pos, 7.), (0.8, rgb(0xe1ffff)));
                ink.disc(((pos.0 - 2., 7.), 1.8), rgb(0xffffff));
            } else {
                ink.ring((pos, 6.6), (1.5, rgb(0x42547a)));
            }
        }
        ink.0
    })
    .w(px(63.))
    .h(px(20.))
}

pub fn logo(width: f32) -> impl IntoElement {
    let scale = width / 252.;
    canvas(move || {
        let mut ink = Ink::new();
        ink.add(|p| p.scale(scale, scale));
        ink.local((5., 4.), 0.);
        ink.add(|p| p.transform([0.932, 0., -0.19, 1., 6., 0.]));
        let mut left = 0.;
        for (i, letter) in "ION HARBOR".chars().enumerate() {
            ink.local((left, 0.), 0.);
            glyph(&mut ink, letter, if i < 3 { 0x59f4d9 } else { 0xecf6ff });
            ink.restore();
            left += match letter {
                'I' => 13.,
                ' ' => 11.,
                _ => 29.6,
            };
        }
        ink.restore();
        for x in [8., 17., 26., 216., 225., 234.] {
            ink.line(&[(x, 51.), (x + 4., 43.)], (3., rgb(0xffa257)));
        }
        ink.line(&[(34., 47.), (58., 47.)], (1., rgb(0x65839e)));
        ink.line(&[(188., 47.), (212., 47.)], (1., rgb(0x65839e)));
        for (i, ch) in "PINBALL".chars().enumerate() {
            ink.word(
                (&ch.to_string(), (74. + i as f32 * 16.5, 51.)),
                (12, 0xc1d4e9),
            );
        }
        ink.0
    })
    .label("Ion Harbor Pinball")
    .role(AccessibilityRole::Image)
    .w(px(width))
    .h(px(56. * scale))
}

fn glyph(ink: &mut Ink, ch: char, color: u32) {
    let c = rgb(color);
    let w = 6.;
    let bowl = [
        (0., 25.),
        (0., 5.),
        (4., 1.),
        (17., 1.),
        (21., 5.),
        (21., 25.),
        (0., 25.),
    ];
    match ch {
        'I' => ink.line(&[(0., 1.), (0., 25.)], (w, c)),
        'O' => ink.line(
            &[
                (0., 5.),
                (4., 1.),
                (16., 1.),
                (20., 5.),
                (20., 21.),
                (16., 25.),
                (4., 25.),
                (0., 21.),
                (0., 5.),
            ],
            (w, c),
        ),
        'N' => ink.line(
            &[
                (0., 25.),
                (0., 1.),
                (3., 1.),
                (17., 25.),
                (20., 25.),
                (20., 1.),
            ],
            (w, c),
        ),
        'H' => {
            for x in [0., 20.] {
                ink.line(&[(x, 1.), (x, 25.)], (w, c));
            }
            ink.line(&[(0., 13.), (20., 13.)], (w, c));
        }
        'A' => {
            ink.line(&bowl[..6], (w, c));
            ink.line(&[(0., 15.), (21., 15.)], (w, c));
        }
        'B' | 'R' => {
            ink.line(
                &[
                    (0., 25.),
                    (0., 1.),
                    (16., 1.),
                    (20., 4.),
                    (20., 10.),
                    (16., 13.),
                    (0., 13.),
                ],
                (w, c),
            );
            if ch == 'B' {
                ink.line(
                    &[(16., 13.), (20., 16.), (20., 22.), (16., 25.), (0., 25.)],
                    (w, c),
                );
            } else {
                ink.line(&[(11., 13.), (20., 25.)], (w, c));
            }
        }
        _ => {}
    }
}

fn rocket(ink: &mut Ink, color: u32) {
    let c = rgb(color);
    ink.line(
        &[
            (5., 11.),
            (9., 5.),
            (14., 2.),
            (18., 2.),
            (18., 6.),
            (15., 11.),
            (9., 15.),
            (5., 11.),
        ],
        (1.6, c),
    );
    ink.line(&[(7., 8.), (4., 8.), (1., 11.), (5., 11.)], (1.6, c));
    ink.line(&[(12., 13.), (12., 16.), (9., 19.), (9., 15.)], (1.6, c));
    ink.disc(((13., 7.), 1.6), c);
    ink.line(&[(5., 15.), (2., 18.)], (1.6, c));
}

fn trophy(ink: &mut Ink, color: u32) {
    let c = rgb(color);
    ink.line(
        &[
            (5., 3.),
            (15., 3.),
            (14., 10.),
            (12., 12.),
            (8., 12.),
            (6., 10.),
            (5., 3.),
        ],
        (1.75, c),
    );
    ink.line(&[(5., 5.), (2., 5.), (2., 8.), (6., 10.)], (1.5, c));
    ink.line(&[(15., 5.), (18., 5.), (18., 8.), (14., 10.)], (1.5, c));
    ink.line(&[(10., 12.), (10., 17.)], (1.8, c));
    ink.line(&[(6., 17.), (14., 17.)], (1.8, c));
}

fn speaker(ink: &mut Ink, color: u32, kind: Icon) {
    let c = rgb(color);
    ink.shape(
        &[
            (1., 7.),
            (5., 7.),
            (10., 3.),
            (10., 17.),
            (5., 13.),
            (1., 13.),
        ],
        c,
    );
    if matches!(kind, Icon::Muted) {
        ink.line(&[(13., 8.), (18., 13.)], (1.9, c));
        ink.line(&[(13., 13.), (18., 8.)], (1.9, c));
    } else {
        for r in [5., 8.] {
            ink.add(|p| {
                p.begin_path()
                    .arc(10., 10., r, -0.75, 0.75)
                    .line_width(1.7)
                    .stroke_color(c)
                    .stroke()
            });
        }
    }
}
