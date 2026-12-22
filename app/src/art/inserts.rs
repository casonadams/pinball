use std::f32::consts::PI;

use nsh_core::prelude::*;
use pinball_core::{Combo, HYPER_GATE, HyperspaceAward, ORBIT_GATE, RAMP_GATE, Rank};

use super::{
    Lights,
    ink::{Ink, Pos, linear, screen, sphere},
};

pub fn instruments(ink: &mut Ink, lights: Lights) {
    gate(ink, ORBIT_GATE, 0x7afcd6);
    gate(ink, HYPER_GATE, 0x80ffaf);
    gate(ink, RAMP_GATE, 0x80e9ff);
    hyper_ladder(ink, lights.ladder, lights.hyper_value);
    multiplier(ink, lights.multiplier);
    let count = lights.rank.required();
    let cells = if lights.rank == Rank::FleetAdmiral {
        count
    } else {
        lights.cells
    };
    let step = PI / f32::from(count);
    for i in 0..count {
        let start = PI + f32::from(i) * step;
        let segment = (
            (pinball_core::CENTER_X, 474.),
            52.,
            start + 0.055,
            start + step - 0.055,
        );
        ink.arc(segment, (6.1, rgb(0x06142a)));
        ink.arc(
            segment,
            (4.2, rgb(if i < cells { 0xffba41 } else { 0x305178 })),
        );
        if i < cells {
            ink.arc(segment, (1.6, rgb(0xfff8a5)));
        }
    }
    let (rank_x, combo_x) = if let Some(goal) = lights.mission {
        goal.draw(ink);
        (39., 345.)
    } else {
        (76., 309.)
    };
    ink.word(("R A N K", (rank_x, 560.)), (7, 0x86b4d2));
    ink.word(
        (&format!("{cells} / {count}"), (rank_x, 576.)),
        (11, 0xf9d687),
    );
    combo(ink, combo_x, lights);
}

fn combo(ink: &mut Ink, combo_x: f32, lights: Lights) {
    if lights.combo_seconds > 0 {
        ink.word(
            (&format!("{}s", lights.combo_seconds), (combo_x, 560.)),
            (9, 0x5df4de),
        );
    } else {
        ink.word(("C O M B O", (combo_x, 560.)), (7, 0x86b4d2));
    }
    for (i, shot) in Combo::ROUTES.into_iter().enumerate() {
        let c = (combo_x + (i as f32 - 1.) * 16., 572.);
        let active = lights.combo & (1 << shot as u8) != 0;
        let tint = if active { 0x5df4de } else { 0x829abc };
        ink.disc((c, 7.), rgb(0x06102a));
        ink.ring((c, 6.4), (1.2, rgb(tint)));
        ink.word((["O", "R", "H"][i], (c.0, c.1 + 2.8)), (8, tint));
    }
}

fn hyper_ladder(ink: &mut Ink, next: HyperspaceAward, points: u64) {
    let title = match next {
        HyperspaceAward::Points => &crate::hud::number(points),
        HyperspaceAward::Jackpot => "JACKPOT",
        HyperspaceAward::CenterPost => "POST",
        HyperspaceAward::ExtraBall => "EXTRA",
        HyperspaceAward::GravityWell => "WELL",
    };
    let center = screen((265., 274.));
    ink.local(center, 0.);
    ink.line(&[(14., 0.), (23., 0.)], (1.25, rgb(0xa37cdc)));
    let shape = [
        (-19., -11.),
        (15., -11.),
        (19., -7.),
        (19., 11.),
        (-15., 11.),
        (-19., 7.),
    ];
    ink.shape(
        &shape,
        linear((0., -11.), (0., 11.), &[0x3b3065, 0x1e1b45, 0x100f2c]),
    );
    ink.line(
        &[shape[0], shape[1], shape[2], shape[3]],
        (0.8, rgb(0xc792ff)),
    );
    ink.word((title, (0., -0.5)), (7, 0xeddcff));
    for (index, award) in HyperspaceAward::LADDER.into_iter().enumerate() {
        let c = ((index as f32 - 2.) * 6.6, 5.4);
        ink.disc((c, 2.85), rgb(0x080d2a));
        if next == award {
            ink.glow((c, 8.), 0xe094ffdc);
            ink.disc((c, 2.2), sphere(c, 2.2, &[0xffffff, 0xffebff, 0xe67aff]));
        } else if index < next as usize {
            ink.disc((c, 2.), rgb(0x9c66db));
        } else {
            ink.ring((c, 1.6), (0.65, rgb(0x765694)));
        }
    }
    ink.restore();
}

fn gate(ink: &mut Ink, center: Pos, color: u32) {
    let (x, y) = super::rails::gate_position(center);
    ink.disc(((x, y), 5.), rgb(0x082f3e));
    ink.ring(((x, y), 4.5), (1., rgb(color)));
    ink.line(
        &[(x - 2.4, y - 0.8), (x, y + 1.7), (x + 2.4, y - 0.8)],
        (1.4, rgb(0xb1ffe0)),
    );
}

fn multiplier(ink: &mut Ink, factor: u64) {
    let (x, y) = screen((124., 104.));
    let color = if factor > 1 { 0xffdb67 } else { 0x99d8ff };
    ink.line(&[(x - 7., y), (x + 7., y)], (13., rgb(0x0c1c3a)));
    ink.word((&format!("×{factor}"), (x, y + 3.3)), (9, color));
}
