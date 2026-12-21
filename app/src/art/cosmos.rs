use std::f32::consts::{PI, TAU};

use nsh_core::prelude::*;

use super::ink::{Ink, Pos, at, linear, sphere};

pub fn sky((w, h): Pos) -> Painter {
    let mut ink = Ink::new();
    if w <= 0.0 || h <= 0.0 {
        return ink.0;
    }
    let radius = w.min(1.6 * h);
    ink.shape(
        &[(0., 0.), (w, 0.), (w, h), (0., h)],
        linear((0., 0.), (w * 0.3, h), &[0x081327, 0x080e21, 0x080a19]),
    );
    ink.glow(((w * 0.46, h * 0.48), radius * 0.64), 0x1846866c);
    ink.glow(((w * 0.75, h * 0.9), radius * 0.44), 0x451e8552);
    ink.glow(((0., h), radius * 0.54), 0x0e68735e);
    background_orbits(&mut ink, (w, h));
    stars(&mut ink, (w, h), ((w * h / 2700.) as usize).clamp(80, 620));
    if w > 750. {
        let r = radius * 0.38;
        let center = (-r * 0.26, h + r * 0.65);
        ink.glow((center, r * 1.36), 0x238ebf86);
        ink.disc(
            (center, r),
            sphere(center, r, &[0x080f22, 0x0b172c, 0x0e1f38, 0x173857]),
        );
        for (offset, width, color) in [
            (0., 1.4, 0x66d7ff85),
            (-4., 4., 0x5bb5fe28),
            (-10., 2., 0x488cc72e),
            (6., 0.7, 0x7edbfe44),
        ] {
            ink.ring((center, r + offset), (width, rgba(color)));
        }
        ink.glow(((r * 0.19, h - r * 0.24), r * 0.45), 0x65dbff42);
        let moon = (w - radius * 0.048, h * 0.14);
        let size = (radius * 0.037).min(w * 0.032);
        ink.glow((moon, size * 2.1), 0x7d65c348);
        ink.disc(
            (moon, size),
            sphere(moon, size, &[0x7165a5, 0x413873, 0x141730, 0x0e1226]),
        );
        ink.disc(
            ((moon.0 + size * 0.18, moon.1 + size * 0.16), size * 0.94),
            rgba(0x0b1023c0),
        );
        ink.ring((moon, size), (0.8, rgba(0x989eed63)));
    }
    ink.0
}

fn background_orbits(ink: &mut Ink, (w, h): Pos) {
    let center = (w * 0.5, h * 0.47);
    ink.local(center, -0.34);
    for (r, alpha) in [(0.58, 0x659cd418), (0.605, 0x659cd40d), (0.76, 0x8393e01b)] {
        ink.add(|p| {
            p.begin_path()
                .ellipse(
                    at((0., 0.)),
                    size(px(w * r), px(h * r * 0.74)),
                    radians(0.),
                    radians(0.),
                    radians(TAU),
                    false,
                )
                .stroke_color(rgba(alpha))
                .line_width(1.)
                .stroke()
        });
    }
    ink.restore();
}

pub fn stars(ink: &mut Ink, (w, h): Pos, count: usize) {
    // Fixed seed keeps all the constellations still across redraws.
    let mut seed = 0x912a62acu32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    for i in 0..count {
        let star = (random() * w, random() * h);
        let radius = random() * w.min(h).min(700.) * 0.0013 + 0.22;
        let color = [0x7096c973, 0x93d4ec87, 0xa0afe855, 0x94a1c63c, 0xaed2f4a1][i % 5];
        if i % 29 == 0 {
            ink.glow((star, radius * 10.), 0x559fff38);
            ink.spark((star, radius * 3.4), 0x9ac6eb);
        } else {
            ink.disc((star, radius), rgba(color));
        }
    }
}

pub fn planet(ink: &mut Ink, center: Pos, r: f32) {
    ink.local(center, -0.32);
    ink.glow(((0., 0.), r * 1.95), 0x9671e054);
    ring_arc(ink, r, PI);
    ink.disc(
        ((0., 0.), r),
        sphere(
            (0., 0.),
            r,
            &[0xffde9f, 0xfa9878, 0xc25478, 0x563979, 0x242353],
        ),
    );
    ink.add(|p| p.save().begin_path().arc(0., 0., r, 0., TAU).clip());
    for (lat, width, color) in [
        (-0.8, 0.09, 0xffe4bda4),
        (-0.58, 0.05, 0xffc595a8),
        (-0.44, 0.13, 0xffad8277),
        (-0.27, 0.022, 0xffdedab3),
        (-0.13, 0.06, 0xa938622a),
        (0.18, 0.05, 0xffb38377),
        (0.34, 0.08, 0x35225848),
        (0.54, 0.05, 0x854b9f70),
        (0.65, 0.1, 0x73386845),
    ] {
        let y = r * lat;
        ink.add(|p| {
            p.begin_path()
                .move_to(-r, y)
                .quadratic_curve_to(at((0., y + 0.33 * r)), at((r, y)))
                .line_width(width * r)
                .stroke_color(rgba(color))
                .stroke()
        });
    }
    ink.restore();
    ink.ring(((0., 0.), r), (0.65, rgba(0xffdac5ad)));
    ring_arc(ink, r, 0.);
    ink.restore();
}

fn ring_arc(ink: &mut Ink, r: f32, start: f32) {
    for (factor, width, color) in [
        (1.82, 0.016, 0xf9ad87cc),
        (1.69, 0.08, 0xfac498ca),
        (1.54, 0.04, 0xffe1a2eb),
        (1.38, 0.11, 0xed9278b5),
        (1.23, 0.018, 0xe492e4b7),
    ] {
        ink.add(|p| {
            p.begin_path()
                .ellipse(
                    at((0., 0.)),
                    size(px(r * factor), px(r * factor * 0.22)),
                    radians(0.),
                    radians(start),
                    radians(start + PI),
                    false,
                )
                .line_width(width * r)
                .stroke_color(rgba(color))
                .stroke()
        });
    }
}
