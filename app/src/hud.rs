mod guide;

pub(super) use guide::{active, charging};

use nsh_core::prelude::*;
use pinball_core::{BallReturn, BallStatus, MissionStatus, Rank, Side, Status};

use crate::{
    Session,
    art::{Icon, balls, icon, logo},
    guidance,
    records::Records,
    theme::*,
};

pub(super) fn number(value: u64) -> String {
    let score = value.to_string();
    let mut output = String::with_capacity(score.len() + score.len() / 3);
    for (i, ch) in score.chars().enumerate() {
        if i != 0 && (score.len() - i).is_multiple_of(3) {
            output.push(',');
        }
        output.push(ch);
    }
    output
}

pub(super) fn build_id() -> Text {
    let id = option_env!("PINBALL_BUILD").unwrap_or(concat!("v", env!("CARGO_PKG_VERSION")));
    typeface(format!("Build {id}"), 12., MUTED).tabular_nums()
}

fn remaining(s: Status) -> u8 {
    match s.ball {
        BallStatus::Ready(left) | BallStatus::Live(left) => left,
        BallStatus::GameOver => 0,
    }
}

fn ball_label(s: Status) -> String {
    match remaining(s) {
        0 => "Game over".to_owned(),
        n => format!("Ball {}/3", 4 - n),
    }
}

fn mission_title(s: Status) -> String {
    if s.tilt_active() {
        return "Tilt".to_owned();
    }
    if s.ball == BallStatus::GameOver {
        return "Game over".to_owned();
    }
    match s.mission {
        MissionStatus::Choose => "Select a mission".to_owned(),
        MissionStatus::Ready(m) | MissionStatus::Active { mission: m, .. } => m.name().to_owned(),
        MissionStatus::Complete { mission, .. } => format!("{} complete", mission.name()),
        MissionStatus::Expired => "Out of fuel".to_owned(),
    }
}

fn objective(s: Status, brief: bool) -> String {
    if s.ball == BallStatus::GameOver {
        return "Choose New game to play again.".to_owned();
    }
    if s.tilt_active() {
        return "Flippers and scoring disabled for this ball.".to_owned();
    }
    match s.mission {
        MissionStatus::Choose if brief => {
            "Hit an orange target, then shoot the blue ramp.".to_owned()
        }
        MissionStatus::Choose => {
            "Hit an orange target, then shoot the blue ramp to start.".to_owned()
        }
        MissionStatus::Ready(_) if s.out_of_fuel() => "Blue ramp to refill and start.".to_owned(),
        MissionStatus::Ready(_) => "Shoot the blue ramp to start.".to_owned(),
        MissionStatus::Active { mission, remaining } => {
            let goal = mission.stage_objective(s.mission_stage);
            if remaining == 1 {
                // Single destinations such as Hyperspace already stand alone.
                goal.trim_start_matches("different ")
                    .strip_suffix('s')
                    .map_or_else(|| goal.to_owned(), |item| format!("1 {item} left"))
            } else {
                format!("{remaining} {goal} left")
            }
        }
        MissionStatus::Complete { points, .. } => {
            format!("+{}  ·  {}", number(points), rank_progress(s))
        }
        MissionStatus::Expired => "Mission ended. Blue ramp for fuel.".to_owned(),
    }
}

fn rank_label(s: Status) -> String {
    if s.rank == Rank::FleetAdmiral {
        return s.rank.name().into();
    }
    let name = match s.rank {
        Rank::LieutenantCommander => "Lt. Cmdr",
        _ => s.rank.name(),
    };
    format!("{name}  {}/{}", s.rank_cells, s.rank.required())
}

fn rank_progress(s: Status) -> String {
    if s.rank == Rank::FleetAdmiral {
        return "Top rank".to_owned();
    }
    format!("Rank {}/{}", s.rank_cells, s.rank.required())
}

fn settled(s: Status) -> String {
    let result = match s.ball_return {
        Some(BallReturn::Save) => "Ball saved".to_owned(),
        Some(BallReturn::Replay) => "Replay".to_owned(),
        Some(BallReturn::Extra) if s.tilted => "Tilt · Extra ball ready".to_owned(),
        Some(BallReturn::Extra) => format!("Extra ball · Bonus +{}", number(s.crash_bonus)),
        None if s.tilted => "Tilt · No crash bonus".to_owned(),
        None if s.crash_bonus > 0 => format!("Crash bonus +{}", number(s.crash_bonus)),
        None => String::new(),
    };
    if s.pending_mission().is_some() {
        format!("{result} · Mission continues")
    } else if matches!(s.ball_return, Some(BallReturn::Save | BallReturn::Replay)) {
        format!("{result} · Launch again")
    } else {
        result
    }
}

fn lit_feature(s: Status) -> Option<String> {
    if s.extra_ball_lit {
        return Some("Extra ball · Aim for an outlane".to_owned());
    }
    if s.replay {
        return Some("Replay lit".to_owned());
    }
    if s.gravity_well {
        return Some("Gravity Well lit".to_owned());
    }
    s.wormhole_destination
        .map(|shot| format!("Replay · {}", shot.name()))
}

fn bonus(s: Status) -> String {
    if s.extra_balls > 0 {
        return format!("Extra balls ×{}", s.extra_balls);
    }
    if s.bonus_lane_lit {
        return "Bonus lane lit".to_owned();
    }
    if s.jackpot_building {
        return "Jackpot building".to_owned();
    }
    if s.banked_bonus > 0 {
        return format!("Bonus {}", number(s.banked_bonus));
    }
    String::new()
}

fn award(s: Status, skill: bool) -> String {
    if !matches!(s.ball, BallStatus::Live(_)) {
        return settled(s);
    }
    if s.tilted {
        return "Tilt".to_owned();
    }
    if s.nudges == 2 {
        return "Tilt warning · Ease off".to_owned();
    }
    if let Some(level) = s.skill_shot.filter(|_| skill) {
        return format!("Skill shot +{}", number(level.points()));
    }
    if let Some(feature) = lit_feature(s) {
        return feature;
    }
    if s.ball_save {
        return "Ball save active".to_owned();
    }
    bonus(s)
}

fn reflex(s: Status) -> &'static str {
    match (s.ramp_reflex_lit, s.hyperspace_reflex_lit) {
        (true, true) => "Reflex · Ramp + Hyperspace",
        (true, _) => "Reflex · Ramp",
        (_, true) => "Reflex · Hyperspace",
        _ => "",
    }
}

pub(super) fn warning(records: Records) -> impl IntoElement {
    dynamic(move || {
        let warning = records.warning();
        (!warning.is_empty()).then(|| typeface(warning, 13., PEACH).role(AccessibilityRole::Alert))
    })
}

// Keep the same line height as the score grows. Allow less space for
// the commas than for the tabular digits, especially on narrow phones.
fn score_line(status: Memo<Status>, room: impl Fn() -> f32 + 'static, size: f32) -> View {
    let score = move || number(status.get().score);
    view().h(px(size * 1.2)).justify_center().child(
        digits(score, size)
            .text_size(move || {
                let ems: f32 = score()
                    .bytes()
                    .map(|c| if c == b',' { 0.32 } else { 0.69 })
                    .sum();
                px((room() / ems).clamp(11., size))
            })
            .label(move || format!("Score {}", score())),
    )
}

pub(super) fn scoreboard(session: Session, width: f32) -> View {
    let status = session.status;
    let record = session.records;
    tile()
        .p_4()
        .gap_3()
        .child(
            view()
                .gap_1()
                .child(
                    row()
                        .justify_between()
                        .child(label("SCORE").text_color(rgb(CYAN)))
                        .child(
                            digits(move || format!("×{}", status.get().multiplier), 16.)
                                .text_color(rgb(CYAN)),
                        ),
                )
                .child(score_line(status, move || width - 38., 43.)),
        )
        .child(
            row()
                .gap_2()
                .child(icon(Icon::Trophy, PEACH))
                .child(typeface("Best", 14., MUTED).flex_1())
                .child(
                    digits(move || number(record.best()), 16.)
                        .text_color(rgb(PEACH))
                        .text_size(move || {
                            px(if record.best() >= 1_000_000_000_000 {
                                10.
                            } else {
                                16.
                            })
                        }),
                ),
        )
        .child(rule())
        .child(
            row()
                .justify_between()
                .child(
                    typeface(move || ball_label(status.get()), 16., ICE)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(balls(move || remaining(status.get()))),
        )
}

pub(super) fn instruments(status: Memo<Status>) -> View {
    view()
        .gap_3()
        .px_1()
        .child(
            row()
                .gap_2()
                .child(icon(Icon::Medal, CYAN))
                .child(label("RANK").flex_1())
                .child(
                    typeface(move || rank_label(status.get()), 14., ICE)
                        .font_weight(FontWeight::BOLD),
                ),
        )
        .child(
            row()
                .gap_2()
                .child(icon(Icon::Bolt, PEACH))
                .child(label("FUEL").flex_1())
                .child(
                    digits(move || fuel(status.get()), 15.)
                        .text_color(move || rgb(fuel_color(status.get(), ICE))),
                ),
        )
        .child(fuel_bar(status))
}

fn fuel(s: Status) -> String {
    match s.ball {
        BallStatus::Ready(_) => "Ready".to_owned(),
        _ => format!("{}s", s.fuel_seconds),
    }
}

fn fuel_color(s: Status, normal: u32) -> u32 {
    if guidance::needs_fuel(s) {
        if s.fuel_seconds <= 6 {
            0xff8c68
        } else {
            0xffd67b
        }
    } else {
        normal
    }
}

fn fuel_bar(status: Memo<Status>) -> View {
    let mut bar = row().gap(px(3.));
    for i in 0..11 {
        bar = bar.child(view().flex_1().h(px(7.)).rounded(px(2.)).bg(move || {
            rgb(match status.get().fuel_seconds {
                seconds if seconds <= i * 3 => 0x293e5a,
                _ => fuel_color(status.get(), CYAN),
            })
        }));
    }
    bar
}

pub(super) fn mission(status: Memo<Status>) -> View {
    tile()
        .p_4()
        .gap_2()
        .child(
            row()
                .gap_2()
                .child(icon(Icon::Aim, PEACH))
                .child(label("MISSION").text_color(rgb(PEACH)).flex_1())
                .child(
                    digits(
                        move || {
                            let s = status.get();
                            match s.mission {
                                MissionStatus::Active { mission, remaining }
                                    if mission.stages() == 1 =>
                                {
                                    let total = mission.stage_total(s.mission_stage);
                                    format!("{}/{}", total.saturating_sub(remaining), total)
                                }
                                MissionStatus::Active { mission, .. } => {
                                    format!("Stage {}/{}", s.mission_stage + 1, mission.stages())
                                }
                                _ => String::new(),
                            }
                        },
                        13.,
                    )
                    .text_color(rgb(PEACH)),
                ),
        )
        .child(
            typeface(move || mission_title(status.get()), 20., ICE).font_weight(FontWeight::BOLD),
        )
        .child(typeface(move || objective(status.get(), false), 15., MUTED))
}

pub(super) fn messages(session: Session) -> View {
    let status = session.status;
    let skill = computed(move || session.play.motion.get().skill_ticks > 0);
    let headline = computed(move || guide::message(session, false));
    view()
        .min_h(px(45.))
        .gap_1()
        .child(
            typeface(
                move || {
                    headline
                        .get()
                        .unwrap_or_else(|| award(status.get(), skill.get()))
                },
                14.,
                PEACH,
            )
            .font_weight(FontWeight::SEMIBOLD)
            .role(AccessibilityRole::Status),
        )
        .child(typeface(move || reflex(status.get()), 13., 0x82f2ac))
        .child(warning(session.records))
}

pub(super) fn compact_score(status: Memo<Status>) -> View {
    // The pause button takes a larger share of the header on small phones.
    // Leave the table still when another digit or thousands separator appears.
    let room = signal(96.);
    view()
        .flex_1()
        .min_w(px(0.))
        .on_layout(move |bounds: &Bounds<Points>| room.set(bounds.size.width.0))
        .child(label("SCORE").text_color(rgb(CYAN)))
        .child(score_line(status, move || room.get(), 24.))
}

fn compact_fuel(status: Status) -> String {
    match status.ball {
        BallStatus::Ready(_) => "Fuel ready".to_owned(),
        _ => format!("Fuel {}s", status.fuel_seconds),
    }
}

fn stats(status: Memo<Status>, view: View, stacked: bool) -> View {
    view.child(digits(move || ball_label(status.get()), 14.))
        .child(
            typeface(move || rank_label(status.get()), 13., ICE).font_weight(FontWeight::SEMIBOLD),
        )
        .child((!stacked).then(|| {
            digits(move || format!("×{}", status.get().multiplier), 14.).text_color(rgb(CYAN))
        }))
        .child(
            digits(move || compact_fuel(status.get()), 13.)
                .text_color(move || rgb(fuel_color(status.get(), MUTED))),
        )
        .child(stacked.then(|| fuel_bar(status)))
}

pub(super) fn compact_stats(status: Memo<Status>) -> View {
    stats(status, row().justify_between(), false)
}

pub(super) fn side_stats(status: Memo<Status>) -> View {
    stats(status, view().gap_1(), true)
}

fn nudge_hint(portrait: bool) -> View {
    let text = if portrait {
        "Tap table to nudge   ←  ↑  →"
    } else {
        "Tap table to nudge"
    };
    let hint = typeface(text, 12., CYAN).font_weight(FontWeight::SEMIBOLD);
    if portrait {
        row()
            .gap_2()
            .child(logo(112.))
            .child(rule().flex_1())
            .child(hint)
    } else {
        view().child(hint)
    }
}

// Show the controls for the held side in order from hinge to tip.
pub(super) fn shot_key(session: Session) -> View {
    let side = computed(move || session.play.motion.get().aiming.map(|(side, _)| side));
    let cue = |(name, mark, color)| {
        view()
            .flex_1()
            .items_center()
            .gap(px(2.))
            .child(typeface(name, 13., color).font_weight(FontWeight::BOLD))
            .child(typeface(mark, 12., MUTED))
    };
    let title = row()
        .gap_3()
        .child(rule().flex_1())
        .child(label(move || match side.get() {
            Some(Side::Left) => "LEFT FLIPPER",
            Some(Side::Right) => "RIGHT FLIPPER",
            None => "FLIPPER MARKS",
        }))
        .child(rule().flex_1());
    view()
        .h(px(64.))
        .gap_1()
        .child(title)
        .child(dynamic(move || {
            let (left, right) = match side.get() {
                Some(Side::Right) => (
                    ("Bumpers", "Before blue", PEACH),
                    ("Orbit", "Green tip", CYAN),
                ),
                Some(Side::Left) => (
                    ("Hyper", "Purple tip", 0xd9adff),
                    ("Bumpers", "Past blue", PEACH),
                ),
                None => (
                    ("Hyper", "Left tip", 0xd9adff),
                    ("Orbit", "Right tip", CYAN),
                ),
            };
            row()
                .gap(px(6.))
                .child(cue(left))
                .child(cue(("Ramp", "Blue mark", 0x70cdff)))
                .child(cue(right))
        }))
}

fn compact_objective(session: Session) -> String {
    let s = session.status.get();
    if session.play.pull().is_some() {
        guide::plunger(session.play)
    } else if matches!(s.mission, MissionStatus::Choose) && !s.tilt_active() {
        objective(s, true)
    } else {
        format!("{} · {}", mission_title(s), objective(s, true))
    }
}

pub(super) fn compact_mission(session: Session, portrait: bool) -> View {
    let status = session.status;
    let skill = computed(move || session.play.motion.get().skill_ticks > 0);
    let opening = computed(move || {
        let s = status.get();
        session.play.pull().is_none()
            && s.ball == BallStatus::Ready(3)
            && s.score == 0
            && !s.redeployed
    });
    let panel = if portrait {
        tile().rounded(px(12.)).px_2()
    } else {
        view()
    };
    panel
        .gap_1()
        .child(
            typeface(move || compact_objective(session), 13., ICE)
                .font_weight(FontWeight::SEMIBOLD)
                .role(AccessibilityRole::Status),
        )
        .child(dynamic(move || {
            if opening.get() {
                return nudge_hint(portrait);
            }
            view().child(typeface(
                move || {
                    let s = status.get();
                    if session.play.pull().is_some() {
                        if s.pending_mission().is_some() {
                            return format!("Release to continue · {}", objective(s, true));
                        }
                        return "Release to launch. At 100%, hold a flipper to aim.".to_owned();
                    }
                    if let Some(message) = guide::message(session, true) {
                        return message;
                    }
                    [award(s, skill.get()), reflex(s).to_owned()]
                        .into_iter()
                        .filter(|line| !line.is_empty())
                        .collect::<Vec<_>>()
                        .join("   ")
                },
                12.,
                PEACH,
            ))
        }))
}
