//! Short, shot-specific guidance for the space beside the desktop table
//! and the two lines next to the phone table.
use nsh_core::prelude::*;
use pinball_core::{
    BallStatus, Combo, GateTarget, HyperspaceAward, MissionGoal, MissionStatus, Shot, Side,
    SkillLevel, Status, Table, TargetBank,
};

use super::{number, objective};
use crate::{
    Session,
    feedback::{Motion, Notice, ReturnCue},
    guidance,
    play::Play,
    records::key_name,
    theme::*,
};

const VIOLET: u32 = 0xd9adff;
const GOLD: u32 = 0xffd67b;

pub(super) fn plunger(play: Play) -> String {
    let Some(strength) = play.pull() else {
        return String::new();
    };
    let table = play.table.get();
    let status = table.status();
    if strength >= 1. {
        if let Some(mission) = status.pending_mission() {
            return mission.name().to_owned();
        }
        let opening = status.rank.opening(table.launch_aim());
        return format!("Aim · {}", opening.name());
    }
    if let Some(level) = SkillLevel::for_charge(strength) {
        if !status.skill_available {
            return "Skill shot collected".into();
        }
        let catch = match level.return_side() {
            Side::Left => "Catch left",
            Side::Right => "Catch right",
        };
        return format!(
            "Skill {} · +{} · {catch}",
            level as u8 + 1,
            number(level.points())
        );
    }
    "Upper field".into()
}

pub(crate) fn charging(session: Session) -> View {
    let play = session.play;
    let status = session.status;
    let names = session.records;
    let mut panel = tile()
        .p_4()
        .gap_2()
        .child(label("PLUNGER").text_color(rgb(PEACH)))
        .child(typeface(move || plunger(play), 17., ICE).font_weight(FontWeight::BOLD))
        .child(rule());
    if status.get().pending_mission().is_some() {
        return panel
            .child(typeface("Release to continue", 15., CYAN).font_weight(FontWeight::SEMIBOLD))
            .child(typeface(move || objective(status.get(), true), 14., ICE));
    }
    panel = panel.child(typeface("Aim at full charge", 13., MUTED));
    for (aim, key) in [
        (Some(Side::Left), Some(0)),
        (None, None),
        (Some(Side::Right), Some(1)),
    ] {
        let selected =
            move || play.charge_percent() == Some(100) && play.table.get().launch_aim() == aim;
        panel = panel.child(
            row()
                .gap_2()
                .justify_between()
                .child(keycap(move || {
                    key.map_or("–".into(), |i| key_name(names.keys()[i]))
                }))
                .child(
                    typeface(move || status.get().rank.opening(aim).name(), 14., ICE)
                        .text_color(move || rgb(if selected() { CYAN } else { MUTED }))
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        );
    }
    panel
}

fn bank_return(target: GateTarget) -> &'static str {
    if target == GateTarget::RightHazard {
        "Red hazards · Hold left for the return."
    } else {
        "Orange targets · Hold left for the return."
    }
}

fn return_hint(cue: ReturnCue) -> (&'static str, &'static str) {
    match cue {
        ReturnCue::Opening(Side::Left) => ("FIRST CATCH", "Hold left to catch."),
        ReturnCue::Opening(Side::Right) => ("FIRST CATCH", "Hold right to catch."),
        ReturnCue::Rollback(Side::Left) => ("ROLLBACK", "Short shot · Hold left to catch."),
        ReturnCue::Rollback(Side::Right) => ("ROLLBACK", "Short shot · Hold right to catch."),
        ReturnCue::Gate(GateTarget::LeftReturn) => {
            ("LEFT RETURN", "Left return · Hold left to catch.")
        }
        ReturnCue::Gate(GateTarget::UpperLanes) => {
            ("UPPER LANES", "Far lanes · Hold right to catch.")
        }
        ReturnCue::Gate(GateTarget::LeftHazard) => {
            ("LEFT HAZARDS", "Left hazards · Hold left to catch.")
        }
        ReturnCue::Gate(GateTarget::Multiplier) => {
            ("MULTIPLIER", "Blue targets · Hold left to catch.")
        }
        ReturnCue::Gate(GateTarget::Refuel) => ("BONUS LANE", "Bonus lane · Hold right to catch."),
        ReturnCue::Gate(bank) => ("BANK SHOT", bank_return(bank)),
        ReturnCue::Pocket(Shot::BlackHole) => ("BLACK HOLE", "Black hole · Hold left to catch."),
        ReturnCue::Pocket(exit) => (
            "WORMHOLE",
            match exit {
                Shot::YellowWormhole => "Pocket 1 exit · Hold left to catch.",
                Shot::RedWormhole => "Pocket 2 exit · Hold right to catch.",
                Shot::GreenWormhole => "Pocket 3 exit · Hold left to catch.",
                _ => "Watch the lit exit for the return.",
            },
        ),
    }
}

fn ramp_hint(table: Table, spun: bool) -> (&'static str, &'static str) {
    let gate = table.upcoming_gate();
    if !spun && guidance::aim_at_spinner(table.status()) {
        return ("REFUEL", "Clear the crest for a full tank.");
    }
    if let Some(gate) = gate.filter(|gate| gate.open) {
        if gate.target == GateTarget::LeftReturn {
            return ("RAMP GATE", "Both down until the ball exits left.");
        }
        return ("RAMP GATE", bank_return(gate.target));
    }
    if let Some(gate) = gate {
        if guidance::via_red_exit(table.status()) {
            return ("RAMP GATE", "Hold both to set up a left catch for Hyper.");
        }
        match table.status().suggested_gate() {
            Some(GateTarget::LeftReturn) if gate.target == GateTarget::LeftReturn => {
                return ("RAMP GATE", "Release for left. Hold right to catch.");
            }
            Some(GateTarget::RightHazard) => {
                let cue = match table.status().goal() {
                    Some(MissionGoal::LaunchBank) => "Hold both for the left launch lane.",
                    Some(MissionGoal::AnyLane) => "Hold both for the launch and bonus lanes.",
                    _ => "Hold both for the red hazards.",
                };
                return ("RAMP GATE", cue);
            }
            Some(GateTarget::Mission) => {
                return ("RAMP GATE", "Hold left alone for orange targets.");
            }
            _ => {}
        }
    }
    if spun {
        ("TANK FULL", "Tank full · Hold right to catch.")
    } else {
        ("RAMP RETURN", "Hold the right flipper to catch.")
    }
}

fn track_hint(table: Table, shot: Shot, motion: Motion) -> (&'static str, &'static str) {
    if let Some(side) = table.rollback_side() {
        return return_hint(ReturnCue::Rollback(side));
    }
    let s = table.status();
    let gate = table.upcoming_gate();
    match shot {
        Shot::Hyperspace if gate.is_none() => ("HYPER RETURN", "Hold the left flipper to catch."),
        Shot::Hyperspace if gate.is_some_and(|g| g.target == GateTarget::LeftHazard) => (
            "LEFT HAZARDS",
            "Both down until Hyper exits to the left hazards.",
        ),
        Shot::Hyperspace if s.suggested_gate() == Some(GateTarget::LeftHazard) => {
            ("LEFT HAZARDS", "Release both for the left hazards.")
        }
        Shot::Hyperspace if s.bonus_lane_lit || guidance::needs_fuel(s) => {
            ("BONUS LANE", "Hold right for the bonus lane. Catch right.")
        }
        Shot::Hyperspace => ("HYPER GATE", "Hold right to switch sides or stay left."),
        Shot::Orbit if gate.is_none() => ("UPPER LANES", "Keep right held for the return."),
        Shot::Orbit if s.goal() == Some(MissionGoal::Bank(TargetBank::Booster)) => {
            if s.suggested_gate() == Some(GateTarget::UpperLanes) {
                ("PINK TARGETS", "Both down for the top pink target.")
            } else {
                ("PINK TARGETS", "Keep right held for the pink bank.")
            }
        }
        Shot::Orbit if gate.is_some_and(|g| g.target == GateTarget::UpperLanes) => (
            "UPPER LANES",
            "Both down until Orbit exits to the far lanes.",
        ),
        Shot::Orbit if s.suggested_gate() == Some(GateTarget::UpperLanes) => {
            ("UPPER LANES", "Release both for the middle and far lanes.")
        }
        Shot::Orbit if s.guides_shot(Shot::Orbit) && s.suggested_gate().is_none() => {
            ("ORBIT", "Keep right held for the upper lanes.")
        }
        Shot::Orbit => (
            "ORBIT GATE",
            "Hold left at the crest for multiplier targets.",
        ),
        _ => ramp_hint(table, motion.spinner_ticks > 0),
    }
}

fn timing(play: Play, table: Table) -> Option<(&'static str, &'static str)> {
    let motion = play.motion.get();
    let (side, aim) = motion.aiming?;
    if !play.flipper_held(side) {
        return Some(("TIMING", "Flip when the ball reaches the gold ring."));
    }
    let title = match motion.cradle(table)? {
        Side::Left => "LEFT CATCH",
        Side::Right => "RIGHT CATCH",
    };
    Some((title, aim.hint))
}

fn guide_card(session: Session) -> (&'static str, &'static str) {
    let play = session.play;
    let table = play.table.get();
    let s = session.status.get();
    if s.tilt_active() {
        return ("TILT", "Flippers return on the next ball.");
    }
    if table.recovering() {
        return ("BALL RETURN", "Hold the right flipper to catch.");
    }
    if let Some(cue) = timing(play, table) {
        return cue;
    }
    if let Some(shot @ (Shot::Orbit | Shot::LaunchRamp | Shot::Hyperspace)) = table.active_shot() {
        return track_hint(table, shot, play.motion.get());
    }
    if let Some((cue, _)) = play.motion.get().return_cue {
        return return_hint(cue);
    }
    match s.mission {
        _ if guidance::aim_at_spinner(s) => ("REFUEL", "Shoot the blue ramp for a full tank."),
        _ if s.guides_shot(Shot::Orbit) => ("AIM FOR ORBIT", "Flip at the green tip on the right."),
        _ if s.guides_shot(Shot::LaunchRamp) => {
            ("AIM FOR RAMP", "Catch the ball. Flip at the blue mark.")
        }
        MissionStatus::Active { .. } => ("MISSION", "Follow the gold arrows to the next target."),
        _ => (
            "LANE LIGHTS",
            "Tap a flipper to shift lights. Fill a row to boost bumpers.",
        ),
    }
}

fn next(s: Status) -> String {
    match s.next_hyperspace {
        HyperspaceAward::Points => number(s.hyperspace_points()),
        HyperspaceAward::Jackpot => format!("Jackpot {}", number(s.jackpot)),
        HyperspaceAward::CenterPost => "Center post".into(),
        HyperspaceAward::ExtraBall => "Light extra ball".into(),
        HyperspaceAward::GravityWell => "Gravity Well".into(),
    }
}

fn combo_value(combo: Combo) -> String {
    match combo.count() {
        0 => number(Combo::AWARD),
        3 => format!("+{}", number(Combo::AWARD)),
        n => format!("{n}/3  ·  {}s", combo.seconds),
    }
}

fn routes(status: Memo<Status>) -> View {
    let mut list = row().gap(px(5.));
    for (shot, name, color) in [
        (Shot::Orbit, "Orbit", CYAN),
        (Shot::LaunchRamp, "Ramp", 0x72dcff),
        (Shot::Hyperspace, "Hyper", VIOLET),
    ] {
        let linked = move || status.get().combo.includes(shot);
        list = list.child(
            row()
                .flex_1()
                .h(px(27.))
                .rounded(px(7.))
                .border_1()
                .justify_center()
                .bg(move || rgb(if linked() { color } else { 0x12243e }))
                .border_color(move || rgb(if linked() { color } else { BORDER }))
                .child(
                    typeface(name, 12., color)
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || rgb(if linked() { DEEP } else { color })),
                ),
        );
    }
    list
}

pub(crate) fn active(session: Session) -> View {
    let status = session.status;
    let hint = computed(move || guide_card(session));
    tile()
        .p_4()
        .gap_2()
        .child(label(move || hint.get().0).text_color(rgb(CYAN)))
        .child(typeface(move || hint.get().1, 14., ICE).min_h(px(39.)))
        .child(rule())
        .child(
            row()
                .justify_between()
                .child(label("COMBO"))
                .child(digits(move || combo_value(status.get().combo), 14.).text_color(rgb(GOLD))),
        )
        .child(routes(status))
        .child(rule())
        .child(
            row()
                .gap_1()
                .justify_between()
                .child(typeface("Hyper", 13., VIOLET).font_weight(FontWeight::BOLD))
                .child(digits(move || next(status.get()), 13.)),
        )
        .child(
            row()
                .justify_between()
                .child(typeface("Multiplier bank", 13., MUTED))
                .child(digits(
                    move || format!("{}/3", status.get().multiplier_targets),
                    13.,
                )),
        )
}

fn live_return(table: Table, motion: Motion) -> Option<String> {
    // Gate decisions last less than a second. Keep them visible while
    // the award is also lit on the apron.
    if let Some(shot @ (Shot::Orbit | Shot::LaunchRamp | Shot::Hyperspace)) = table.active_shot() {
        return Some(match (shot, motion.notice) {
            (Shot::LaunchRamp, Some(Notice::Promoted(rank)))
                if !table.upcoming_gate().is_some_and(|gate| gate.open) =>
            {
                format!("Promoted to {} · Hold right to catch.", rank.name())
            }
            (Shot::Hyperspace, Some(Notice::Combo)) if table.upcoming_gate().is_some() => {
                format!("Combo +{} · Hold right to switch.", number(Combo::AWARD))
            }
            _ => track_hint(table, shot, motion).1.into(),
        });
    }
    if let Some((
        cue @ (ReturnCue::Pocket(_)
        | ReturnCue::Gate(
            GateTarget::LeftReturn | GateTarget::UpperLanes | GateTarget::LeftHazard,
        )),
        _,
    )) = motion.return_cue
    {
        return Some(return_hint(cue).1.into());
    }
    None
}

pub(super) fn message(session: Session, compact: bool) -> Option<String> {
    let s = session.status.get();
    if !matches!(s.ball, BallStatus::Live(_)) || s.tilted || s.nudges >= 2 {
        return None;
    }
    let motion = session.play.motion.get();
    let table = session.play.table.get();
    if compact && let Some(hint) = live_return(table, motion) {
        return Some(hint);
    }
    if compact && let Some((_, hint)) = timing(session.play, table) {
        return Some(hint.into());
    }
    match motion.notice {
        Some(Notice::Promoted(rank)) => return Some(format!("Promoted to {}", rank.name())),
        Some(Notice::Combo) => return Some(format!("Combo +{}", number(Combo::AWARD))),
        Some(Notice::Jackpot(pot)) => return Some(format!("Jackpot +{}", number(pot))),
        Some(Notice::Multiplier(n)) => return Some(format!("Field multiplier ×{n}")),
        Some(Notice::Attack(n)) => return Some(format!("Attack bumpers ×{}", 1 << n)),
        Some(Notice::Launch(n)) => return Some(format!("Launch bumper ×{}", 1 << n)),
        Some(Notice::Kickback) => return Some("Kickback".into()),
        Some(Notice::Fuel(gain)) => return Some(format!("Fuel +{gain}s")),
        _ => {}
    }
    if motion.skill_ticks > 0 && s.skill_shot.is_some() {
        return None;
    }
    if compact {
        if let Some((cue, _)) = motion.return_cue {
            return Some(return_hint(cue).1.into());
        }
        if guidance::aim_at_spinner(s) {
            return Some("Shoot the blue ramp for a full tank.".into());
        }
        if s.combo.count() > 0 && s.combo.seconds > 0 {
            return Some(format!(
                "Combo {}  ·  Hyper {}",
                combo_value(s.combo),
                next(s)
            ));
        }
    }
    table.active_shot().map(|shot| shot.name().to_owned())
}
