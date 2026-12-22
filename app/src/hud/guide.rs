//! Short, shot-specific guidance for the space beside the desktop table
//! and the two lines above the phone table.
use nsh_core::prelude::*;
use pinball_core::{
    BallStatus, Combo, GateTarget, HyperspaceAward, MissionStatus, Rank, Shot, Side, SkillLevel,
    Status, Table,
};

use super::{live_tilt, number};
use crate::{
    Session,
    feedback::{Motion, Notice, ReturnCue},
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
        let opening = status.rank.opening(table.launch_aim());
        return format!("Aim · {}", opening.name());
    }
    if let Some(level) = SkillLevel::for_charge(strength) {
        if !status.skill_available {
            return "Skill shot collected".into();
        }
        return format!("Skill {} · +{}", level as u8 + 1, number(level.points()));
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
        .child(rule())
        .child(typeface("Aim at full charge", 13., MUTED));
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

fn catch_hint(side: Side, s: Status) -> &'static str {
    if s.gravity_well {
        return "Flip on blue for the well. Catch right.";
    }
    if let Some(hint) = bank_hint(side, s) {
        return hint;
    }
    let next_mission = matches!(
        s.mission,
        MissionStatus::Choose | MissionStatus::Complete { .. }
    );
    match side {
        Side::Left => left_shot(s, next_mission),
        Side::Right => right_shot(s, next_mission),
    }
}

fn left_shot(s: Status, next_mission: bool) -> &'static str {
    if s.bonus_lane_lit || s.fuel_seconds < 12 || next_mission || s.guides_shot(Shot::Orbit) {
        "Purple tip, then hold right to refuel."
    } else if s.guides_shot(Shot::LaunchRamp) {
        "Release, then flip on blue for the ramp."
    } else if s.guides_shot(Shot::YellowWormhole) {
        "Flip on yellow near the hinge for pocket 1."
    } else if s.guides_shot(Shot::GreenWormhole) {
        "Flip just past yellow for pocket 3."
    } else if s.guides_shot(Shot::RedWormhole) {
        "Purple tip, then hold right for pocket 2."
    } else {
        "Release, then flip at the purple tip for Hyper."
    }
}

fn right_shot(s: Status, next_mission: bool) -> &'static str {
    if next_mission || s.fuel_seconds == 0 || s.guides_shot(Shot::Hyperspace) {
        "Green tip, then hold left on Orbit."
    } else if s.guides_shot(Shot::LaunchRamp) {
        "Release, then flip on blue for the ramp."
    } else if s.guides_shot(Shot::Orbit) {
        "Release, then flip at the green tip for Orbit."
    } else if s.guides_shot(Shot::RedWormhole) {
        "Flip on red near the hinge for pocket 2."
    } else if s.guides_shot(Shot::GreenWormhole) {
        "Flip just before the green tip for pocket 3."
    } else if s.guides_shot(Shot::YellowWormhole) {
        "Green tip, then hold left for pocket 1."
    } else if s.combo.includes(Shot::Orbit) && !s.combo.includes(Shot::LaunchRamp) {
        "Release, then flip on blue for the ramp."
    } else {
        "Flip on blue for Ramp or green for Orbit."
    }
}

fn bank_hint(side: Side, s: Status) -> Option<&'static str> {
    match (side, s.suggested_gate()) {
        (Side::Right, Some(GateTarget::RightHazard)) => {
            Some("Flip on blue, then hold both for red targets.")
        }
        (Side::Right, Some(GateTarget::Mission)) => {
            Some("Flip on blue, then hold left alone for orange.")
        }
        (Side::Right, Some(GateTarget::Multiplier)) => Some("Green tip, then hold left on Orbit."),
        (Side::Left, Some(GateTarget::Refuel | GateTarget::Mission)) => {
            Some("Purple tip, then hold right to refuel.")
        }
        (Side::Right, None)
            if matches!(s.mission, MissionStatus::Complete { .. })
                && matches!(s.rank, Rank::Admiral | Rank::FleetAdmiral) =>
        {
            Some("Flip on blue, then hold left alone for Maelstrom.")
        }
        _ => None,
    }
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
        ReturnCue::Bank(bank) => ("BANK SHOT", bank_return(bank)),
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

fn ramp_hint(table: Table) -> (&'static str, &'static str) {
    let gate = table.upcoming_gate();
    if let Some(gate) = gate.filter(|gate| gate.open) {
        return ("RAMP GATE", bank_return(gate.target));
    }
    if gate.is_some() {
        match table.status().suggested_gate() {
            Some(GateTarget::RightHazard) => {
                return ("RAMP GATE", "Hold both for the red hazards.");
            }
            Some(GateTarget::Mission) => {
                return ("RAMP GATE", "Hold left alone for orange targets.");
            }
            _ => {}
        }
    }
    ("RAMP RETURN", "Hold the right flipper to catch.")
}

fn track_hint(table: Table, shot: Shot) -> (&'static str, &'static str) {
    if table.rolling_back() {
        return if shot == Shot::Orbit {
            ("ROLLBACK", "Short shot · Hold left to catch.")
        } else {
            ("ROLLBACK", "Short shot · Hold right to catch.")
        };
    }
    let s = table.status();
    match shot {
        Shot::Hyperspace if table.upcoming_gate().is_some() => {
            ("HYPER GATE", "Hold right to refuel or stay left to catch.")
        }
        Shot::Hyperspace => ("HYPER RETURN", "Hold the left flipper to catch."),
        Shot::Orbit if table.upcoming_gate().is_none() => {
            ("UPPER LANES", "Keep right held for the return.")
        }
        Shot::Orbit if s.guides_shot(Shot::Orbit) && s.suggested_gate().is_none() => {
            ("ORBIT", "Keep right held for the upper lanes.")
        }
        Shot::Orbit => (
            "ORBIT GATE",
            "Hold left at the crest for multiplier targets.",
        ),
        _ => ramp_hint(table),
    }
}

fn guide_card(session: Session) -> (&'static str, &'static str) {
    let play = session.play;
    let table = play.table.get();
    let s = session.status.get();
    if live_tilt(s) {
        return ("TILT", "Flippers return on the next ball.");
    }
    if table.recovering() {
        return ("BALL RETURN", "Hold the right flipper to catch.");
    }
    if let Some(side) = play.motion.get().cradle(table) {
        let title = if side == Side::Left {
            "LEFT CATCH"
        } else {
            "RIGHT CATCH"
        };
        return (title, catch_hint(side, s));
    }
    if let Some((cue, _)) = play.motion.get().return_cue {
        return return_hint(cue);
    }
    match table.active_shot() {
        Some(shot @ (Shot::LaunchRamp | Shot::Hyperspace | Shot::Orbit)) => track_hint(table, shot),
        _ if s.guides_shot(Shot::Orbit) => ("AIM FOR ORBIT", "Flip at the green tip on the right."),
        _ if s.guides_shot(Shot::LaunchRamp) => {
            ("AIM FOR RAMP", "Catch the ball. Flip at the blue mark.")
        }
        _ if s.fuel_seconds == 0 => ("REFUEL", "Cross the green strip below the targets."),
        _ if matches!(s.mission, MissionStatus::Active { .. }) => {
            ("MISSION", "Follow the gold arrows to the next target.")
        }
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
            (Shot::LaunchRamp, Some(Notice::Promoted(rank))) => {
                format!("Promoted to {} · Hold right to catch.", rank.name())
            }
            (Shot::Hyperspace, Some(Notice::Combo)) if table.upcoming_gate().is_some() => {
                format!("Combo +{} · Hold right to refuel.", number(Combo::AWARD))
            }
            _ => track_hint(table, shot).1.into(),
        });
    }
    if let Some((cue @ ReturnCue::Pocket(_), _)) = motion.return_cue {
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
    match motion.notice {
        Some(Notice::Promoted(rank)) => return Some(format!("Promoted to {}", rank.name())),
        Some(Notice::Combo) => return Some(format!("Combo +{}", number(Combo::AWARD))),
        Some(Notice::Jackpot(pot)) => return Some(format!("Jackpot +{}", number(pot))),
        Some(Notice::Multiplier(n)) => return Some(format!("Field multiplier ×{n}")),
        Some(Notice::Attack(n)) => return Some(format!("Attack bumpers ×{}", 1 << n)),
        Some(Notice::Launch(n)) => return Some(format!("Launch bumper ×{}", 1 << n)),
        Some(Notice::Kickback) => return Some("Kickback".into()),
        _ => {}
    }
    if motion.skill_ticks > 0 && s.skill_shot.is_some() {
        return None;
    }
    if compact {
        if let Some((cue, _)) = motion.return_cue {
            return Some(return_hint(cue).1.into());
        }
        if let Some(side) = motion.cradle(table) {
            return Some(catch_hint(side, s).into());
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
