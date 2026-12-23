use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_core::{canvas::CanvasTextAlign, prelude::*};
use pinball_core::{
    BallStatus, CENTER_POST, CENTER_POST_RADIUS, FLIPPER_RADIUS, Flipper, GateTarget, LAUNCH_X,
    RADIUS, Shot, Side, SkillLevel, Table,
};

use super::ink::{Ink, Pos, elevated, linear, screen, sphere};
use super::{cabinet, coach::Preview, effects};
use crate::feedback::{Motion, ReturnCue};

pub(super) fn draw(
    ink: &mut Ink,
    table: Table,
    (charge, motion, preview): (Option<f32>, Motion, Option<&Preview>),
) {
    let status = table.status();
    super::spinner::draw(ink, motion.spinner_ticks);
    if table.is_live() {
        effects::highlights(ink, table, motion);
    }
    if status.center_post {
        let c = screen(CENTER_POST);
        ink.glow((c, 18.), 0xff9e57ae);
        ink.disc(
            (c, CENTER_POST_RADIUS),
            sphere(c, 8., &[0xffffff, 0xffca42, 0xcc5034]),
        );
    }
    for bat in table.flippers() {
        flipper(ink, bat, status.tilt_active());
    }
    if let Some(plan) = preview
        && !status.tilted
    {
        plan.insert(ink, table.flippers());
    }
    indicators(ink, table, (charge, motion));
    if status.ball == BallStatus::GameOver {
        return;
    }
    let position = screen(table.position());
    if table.is_live() {
        trail(ink, motion);
    } else {
        ink.glow((position, 19.), 0x24f9ebc4);
        let (x, y) = position;
        ink.line(&[(x - 7., y + 7.), (x + 7., y + 7.)], (4., rgb(0xffb759)));
    }
    ball(ink, table.position(), table.elevation());
}

fn indicators(ink: &mut Ink, table: Table, (charge, motion): (Option<f32>, Motion)) {
    let preview = charge.and_then(SkillLevel::for_charge);
    let catch = match motion.return_cue {
        Some((ReturnCue::Opening(arm) | ReturnCue::Rollback(arm), _)) => Some(arm),
        Some((ReturnCue::Gate(target), _)) if table.active_shot().is_none() => Some(match target {
            GateTarget::UpperLanes | GateTarget::Refuel => Side::Right,
            _ => Side::Left,
        }),
        Some((
            ReturnCue::Pocket(Shot::YellowWormhole | Shot::GreenWormhole | Shot::BlackHole),
            _,
        )) => Some(Side::Left),
        Some((ReturnCue::Pocket(Shot::RedWormhole), _)) => Some(Side::Right),
        _ if charge == Some(1.) => Some(table.launch_aim().unwrap_or(Side::Right)),
        _ => preview.map(SkillLevel::return_side),
    };
    if let Some(side) = catch.filter(|_| !table.status().tilt_active()) {
        catch_light(ink, table.flippers()[side as usize]);
    }
    let lit = preview
        .or_else(|| table.skill_level())
        .filter(|_| table.status().skill_available)
        .map_or(0, |s| s as usize + 1);
    super::shooter::indicators(ink, lit, motion.shooter_gates);
    if let Some(strength) = charge {
        let tint = if preview.is_some() {
            0xffd164
        } else {
            0x62fbe6
        };
        cabinet::power(ink, strength, tint);
        let meter = [
            screen((LAUNCH_X, 553.)),
            screen((LAUNCH_X, 553. - 55. * strength)),
        ];
        ink.line(&meter, (8., rgb(0x084763)));
        ink.line(&meter, (4.5, rgb(tint)));
    }
}

// Keep the cue below the pivot, clear of both the incoming ball and
// the colored timing marks. It gives way to the aim line on a catch.
fn catch_light(ink: &mut Ink, bat: Flipper) {
    let (x, y) = screen(bat.pivot);
    ink.glow(((x, y + 20.), 15.), 0xffcc564f);
    for offset in [14., 21.] {
        let arrow = [
            (x - 7., y + offset + 4.),
            (x, y + offset),
            (x + 7., y + offset + 4.),
        ];
        ink.line(&arrow, (5., rgb(0x071729)));
        ink.line(&arrow, (2.6, rgb(0xffda72)));
    }
}

fn trail(ink: &mut Ink, motion: Motion) {
    let accent = effects::accent(motion.hit);
    for (i, points) in motion.tail.windows(2).enumerate() {
        let (a, b) = (
            elevated(points[0], motion.heights[i]),
            elevated(points[1], motion.heights[i + 1]),
        );
        if (a.0 - b.0).hypot(a.1 - b.1) < 16. {
            ink.line(
                &[a, b],
                (2. + i as f32, rgba((accent << 8) | (20 + 12 * i as u32))),
            );
        }
    }
    if motion.flash > 0 {
        let c = elevated(motion.contact, motion.contact_height);
        let fade = f32::from(motion.flash) / 48.;
        let x = c.0.clamp(50., pinball_core::WIDTH - 50.);
        let y = (c.1 - 30. + 14. * fade).max(37.);
        let points = format!("+{}", crate::hud::number(motion.points));
        ink.add(|p| {
            p.save()
                .global_alpha((fade * 2.).min(1.))
                .font("800 11px sans-serif")
                .text_align(CanvasTextAlign::Center)
                .stroke_style(rgb(0x05091c))
                .line_width(2.8)
                .stroke_text(&points, x, y)
                .fill_color(rgb(0xffe69a))
                .fill_text(&points, x, y)
        });
        ink.restore();
    }
    if motion.flash > 28 {
        let t = f32::from(motion.flash - 28) / 20.;
        let c = elevated(motion.contact, motion.contact_height);
        ink.glow((c, 25.), (accent << 8) | (t * 150.) as u32);
        ink.local(c, 0.);
        for n in 0..8 {
            let angle = n as f32 * TAU / 8.;
            let offset = |r: f32| (angle.cos() * r, angle.sin() * r);
            let r = 23. - 15. * t;
            ink.line(
                &[offset(r), offset(r + 5. * t)],
                (1.6, rgba((accent << 8) | (t * 255.) as u32)),
            );
        }
        ink.restore();
    }
}

pub(super) fn ball(ink: &mut Ink, at: Pos, elevation: f32) {
    let (x, y) = elevated(at, elevation);
    let c = (x, y);
    let r = RADIUS * (1. + elevation * 0.005);
    let (sx, sy) = screen(at);
    let shadow = (sx + 1. + elevation * 0.18, sy + 3.);
    ink.glow((shadow, 10. + elevation * 0.2), 0x000513ca);
    ink.disc((shadow, RADIUS + 0.7), rgba(0x00051385));
    ink.glow((c, 12.), 0xd4fffc90);
    ink.disc((c, r + 0.55), rgb(0x040917));
    ink.disc(
        (c, r),
        sphere(c, r, &[0xffffff, 0xebf8ff, 0x8faed4, 0x354775, 0x96c9ed]),
    );
    ink.ring((c, r - 0.3), (0.85, rgb(0xefffff)));
    ink.disc(((x - 2., y - 2.5), 1.8), rgb(0xffffff));
    ink.line(
        &[(x + 1., y + 3.9), (x + 3.2, y + 2.4)],
        (1., rgb(0xffe6be)),
    );
}

pub(super) fn flipper(ink: &mut Ink, bat: Flipper, tilted: bool) {
    let a = screen(bat.pivot);
    let b = screen(bat.tip);
    let d = (b.0 - a.0, b.1 - a.1);
    let len = d.0.hypot(d.1);
    ink.local(a, d.1.atan2(d.0));
    let line = [(0., 0.), (len, 0.)];
    let edge = if tilted {
        0x7f5262
    } else if bat.raised {
        0xffce60
    } else {
        0x47e5dc
    };
    let sign = d.0.signum();
    ink.add(|p| p.scale(1., sign));
    ink.line(
        &[(0., 3.), (len, 3.)],
        (FLIPPER_RADIUS * 2.6, rgba(0x030818ef)),
    );
    // Keep the striking edge flush with the guide. Taper the moulded
    // cover over a dark rubber skirt with the full collision profile.
    ink.line(&line, (FLIPPER_RADIUS * 2.3, rgb(0x06132b)));
    ink.line(&line, (FLIPPER_RADIUS * 2., rgb(0x235067)));
    let heel = FLIPPER_RADIUS + 1.;
    let tip = FLIPPER_RADIUS - 1.5;
    let cover = |p: Painter, inset| {
        p.begin_path()
            .arc(
                len + FLIPPER_RADIUS - tip,
                tip - FLIPPER_RADIUS,
                tip - inset,
                -FRAC_PI_2,
                FRAC_PI_2,
            )
            .arc(
                0.,
                heel - FLIPPER_RADIUS,
                heel - inset,
                FRAC_PI_2,
                3. * FRAC_PI_2,
            )
            .close_path()
    };
    let white = linear((0., -5.), (0., 6.), &[0xffffff, 0xe2f9ff, 0x84abca]);
    ink.add(|p| {
        let p = cover(p, 0.).fill_style(rgb(edge)).fill();
        cover(p, 1.9).fill_style(white).fill()
    });
    if !tilted {
        effects::inserts(ink, len, d.0 < 0.);
    }
    ink.disc(((0., 0.9), 4.2), rgb(0x203853));
    ink.disc(
        ((0., 0.9), 3.1),
        sphere((0., 0.9), 3.1, &[0xffffff, 0x9fb7cb, 0x3f5972]),
    );
    ink.restore();
}
