use std::f32::consts::TAU;

use nsh_core::prelude::*;
use pinball_core::{Combo, Gate, GateTarget, Nudge, Shot, Table, TableEvent};

use super::{
    ink::{Ink, Pos, linear, screen},
    rails,
};
use crate::{
    feedback::{Motion, Notice},
    hud::number,
    theme::{CYAN, PEACH},
};

const GOLD: u32 = 0xffda72;

pub fn accent(contact: Option<TableEvent>) -> u32 {
    match contact {
        Some(TableEvent::Shot(shot)) => rails::legend(shot).1,
        Some(TableEvent::Lane(_) | TableEvent::Reentry(_) | TableEvent::Refuel(_)) => CYAN,
        Some(TableEvent::Slingshot) => 0xff6986,
        Some(TableEvent::SatelliteBumper) => 0xce97ff,
        Some(TableEvent::LaunchBumper) => 0x51dbff,
        _ => GOLD,
    }
}

pub fn highlights(ink: &mut Ink, table: Table, motion: Motion) {
    let s = table.status();
    if s.tilted {
        readout(ink, "TILT", 0xff7388);
        return;
    }
    if table.recovering() {
        readout(ink, "BALL RETURN", CYAN);
        return;
    }
    if let Some((direction, ticks)) = motion.nudge {
        nudge(
            ink,
            (direction, ticks),
            if s.nudges == 2 { PEACH } else { CYAN },
        );
    }
    if let Some(gate) = table.upcoming_gate() {
        diverter(ink, gate);
    }
    if let Some(award) = motion.notice {
        let (message, color) = announcement(award);
        let left = motion.notice_ticks as f32 / Motion::DURATION as f32;
        ink.add(|p| p.save().global_alpha((left * 6.).min(1.)));
        readout(ink, &message, color);
        ink.restore();
        if matches!(
            award,
            Notice::Promoted(_) | Notice::Complete(_) | Notice::Combo | Notice::Jackpot(_)
        ) {
            celebrate(ink, (1. - left, color));
        }
    } else if s.combo.count() > 0 {
        readout(
            ink,
            &format!("{} / 3    ·    {}s", s.combo.count(), s.combo.seconds),
            CYAN,
        );
    }
    if motion.cradle(table).is_some() {
        let c = screen(table.position());
        ink.glow((c, 16.), 0x4affdf88);
        ink.ring((c, 8.8), (1.2, rgb(CYAN)));
    }
}

// Run a pair of chevrons toward the rail without shifting the playfield.
fn nudge(ink: &mut Ink, (direction, ticks): (Nudge, u32), color: u32) {
    let (origin, angle) = match direction {
        Nudge::Left => ((8. - pinball_core::WING, 255.), TAU / 2.),
        Nudge::Up => ((150., 12.), -TAU / 4.),
        Nudge::Right => ((292. + pinball_core::WING, 255.), 0.),
    };
    let left = ticks as f32 / Motion::NUDGE_TICKS as f32;
    ink.local(origin, angle);
    ink.add(|p| p.global_alpha((left * 2.).min(1.)));
    ink.glow(((1., 0.), 32.), (color << 8) | 0xad);
    for x in [4., 13.] {
        let tip = x - 12. * left * left;
        let arrow = [(tip - 6., -8.), (tip, 0.), (tip - 6., 8.)];
        ink.line(&arrow, (6., rgb(0x041225)));
        ink.line(&arrow, (3., rgb(color)));
    }
    ink.restore();
}

fn announcement(notice: Notice) -> (String, u32) {
    match notice {
        Notice::Selected => ("RAMP LIT".into(), PEACH),
        Notice::Started => ("MISSION START".into(), GOLD),
        Notice::Stage => ("NEXT STAGE".into(), GOLD),
        Notice::Complete(points) => (format!("+{}", number(points)), GOLD),
        Notice::Promoted(rank) => (rank.name().to_uppercase(), GOLD),
        Notice::Multiplier(n) => (format!("×{n}  FIELD"), CYAN),
        Notice::Attack(n) => (format!("ATTACK  ×{}", 1 << n), PEACH),
        Notice::Launch(n) => (format!("LAUNCH  ×{}", 1 << n), 0x63ddff),
        Notice::Kickback => ("KICKBACK".into(), CYAN),
        Notice::Combo => (format!("+{}  COMBO", number(Combo::AWARD)), CYAN),
        Notice::Jackpot(points) => (format!("+{}", number(points)), 0xeaadff),
        Notice::Extra => ("EXTRA BALL".into(), GOLD),
        Notice::Replay => ("REPLAY".into(), CYAN),
        Notice::Shield => ("CENTER POST".into(), 0xd8a1ff),
        Notice::Well => ("WELL LIT".into(), 0xd8a1ff),
        Notice::Outlanes => ("EXTRA LIT".into(), PEACH),
        Notice::Bonus => ("BONUS".into(), GOLD),
    }
}

fn readout(ink: &mut Ink, title: &str, color: u32) {
    ink.local((149., 483.), 0.);
    let slit = [
        (-47., -9.),
        (47., -9.),
        (53., -3.),
        (53., 5.),
        (49., 9.),
        (-49., 9.),
        (-53., 5.),
        (-53., -3.),
        (-47., -9.),
    ];
    ink.shape(
        &slit,
        linear((0., -10.), (0., 10.), &[0x1e3559, 0x09152c, 0x060e21]),
    );
    ink.line(&slit, (0.9, rgba((color << 8) | 0xa0)));
    ink.word(
        (title, (0., 3.6)),
        (if title.len() > 13 { 9 } else { 10 }, color),
    );
    ink.restore();
}

fn celebrate(ink: &mut Ink, (age, color): (f32, u32)) {
    for j in 0..16 {
        let f = (age * 1.5 - (j % 4) as f32 * 0.12).clamp(0., 1.);
        let a = TAU * (0.52 + 0.46 * j as f32 / 15.);
        let r = 25. + f * (42. + (j % 3) as f32 * 10.);
        let c = (147. + a.cos() * r, 397. + a.sin() * r);
        let size = (1. - (2. * f - 1.).powi(2)) * 4.;
        if size > 0.1 {
            ink.glow((c, size * 2.6), (color << 8) | 0x88);
            ink.spark((c, size), color);
        }
    }
}

fn diverter(ink: &mut Ink, gate: Gate) {
    let (x, y) = screen(gate.position);
    let (color, end) = match (gate.target, gate.open) {
        (GateTarget::Multiplier, false) => (CYAN, (x + 11., y)),
        (GateTarget::Multiplier, true) => (0x83dcff, (x + 3., y + 10.)),
        (GateTarget::Refuel, false) => (0xd9adff, (x + 4., y + 10.)),
        (GateTarget::Refuel, true) => (0x77f6b3, (x - 2., y + 11.)),
        (GateTarget::Mission, true) => (0xffb25c, (x - 6., y + 9.)),
        (GateTarget::RightHazard, true) => (0xff637d, (x + 10., y - 5.)),
        (_, false) => (0x72dcff, (x + 4., y + 10.)),
    };
    ink.glow(((x, y), 18.), (color << 8) | 0xad);
    ink.line(&[(x, y), end], (2.9, rgb(0x103055)));
    ink.line(&[(x, y), end], (1.65, rgb(color)));
    if gate.open {
        let (dx, dy) = (end.0 - x, end.1 - y);
        for step in [1.45, 1.94] {
            let next = (x + step * dx, y + step * dy);
            ink.disc((next, 1.7), rgb(color));
        }
    }
    ink.disc(((x, y), 2.), rgb(0xf5fff7));
}

pub fn inserts(ink: &mut Ink, length: f32, right: bool) {
    let tip = if right { Shot::Orbit } else { Shot::Hyperspace };
    for (start, end, shot) in [
        (23.5, 29., Shot::LaunchRamp),
        (if right { 52. } else { 50.5 }, length - 1., tip),
    ] {
        let a: Pos = (start, 0.);
        let b = (end, 0.);
        ink.line(&[a, b], (5.7, rgb(0x183553)));
        ink.line(&[a, b], (3.7, rgb(rails::legend(shot).1)));
        ink.line(&[(start, -0.7), (end, -0.7)], (0.85, rgba(0xffffffbc)));
    }
}
