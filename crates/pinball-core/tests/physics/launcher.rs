use pinball_core::{
    FIELD_WIDTH, LANE_EXIT_Y, LAUNCH_BEND, LAUNCH_RAIL, LAUNCH_X, Mission, MissionStatus, RADIUS,
    Side, Spot, TICKS_PER_SECOND, Table, TableEvent, Target, TargetBank,
};

use super::tick;

#[test]
fn stronger_launch_travels_farther() {
    let mut soft = Table::default();
    let mut hard = Table::default();
    soft.launch(0.1);
    hard.launch(0.9);
    tick(&mut soft, 24);
    tick(&mut hard, 24);
    assert!(hard.position().1 + 40.0 < soft.position().1);
}

#[test]
fn skill_switches_feed_the_near_or_far_arm_without_a_second_flip() {
    use pinball_core::{Side::*, SkillLevel::*};
    for (ms, level, arm) in [
        (0, One, Right),
        (120, Two, Right),
        (157, Two, Right),
        (158, Three, Left),
        (230, Three, Left),
        (290, Four, Left),
        (350, Five, Left),
        (422, Six, Left),
    ] {
        let mut table = Table::default();
        table.launch(ms as f32 / 850.);
        table.set_flipper(arm, true);
        tick(&mut table, 5 * TICKS_PER_SECOND as usize);
        let held = table.position();
        assert_eq!(table.status().skill_shot, Some(level));
        assert_eq!(level.return_side(), arm);
        let pivot = table.flippers()[arm as usize].pivot;
        assert!(
            (held.0 - pivot.0).abs() < 6. && (held.1 - pivot.1).abs() < 20.,
            "{ms} {held:?}"
        );
        tick(&mut table, 40);
        assert_eq!(table.position(), held);
    }
}

#[test]
fn all_full_strokes_follow_the_wire_and_leave_on_the_tangent() {
    let (cx, cy) = LAUNCH_BEND;
    for (left, right) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut table = Table::default();
        table.set_flipper(Side::Left, left);
        table.set_flipper(Side::Right, right);
        table.launch(1.);
        let mut last_step: Option<(f32, f32)> = None;
        let mut bend_ticks = 0;
        for _ in 0..TICKS_PER_SECOND {
            let before = table.position();
            assert_eq!(table.tick(), None);
            let (x, y) = table.position();
            let step = (x - before.0, y - before.1);
            // No single-frame kick at either end of the bend.
            if let Some((dx, dy)) = last_step {
                assert!((step.0 - dx).hypot(step.1 - dy) < 0.5);
            }
            last_step = Some(step);
            if y >= cy {
                assert_eq!(x, LAUNCH_X);
            } else if table.status().ball_save {
                assert!(x < LAUNCH_RAIL[0].0 - RADIUS);
                assert!((y - LANE_EXIT_Y).abs() < 1.);
                assert!(step.0 < -2. && step.1.abs() < 1.);
                break;
            } else {
                let radius = (x - cx).hypot(y - cy);
                assert!((radius - (LAUNCH_X - cx)).abs() < 0.01);
                assert!(step.0 <= 0. && step.1 < 0.);
                bend_ticks += 1;
            }
        }
        assert!(bend_ticks > 16 && table.status().ball_save);
        assert!(table.status().skill_shot.is_none());
    }
}

#[test]
fn unrestricted_plunge_banks_off_the_far_red_plate_and_returns_right() {
    let mut table = Table::default();
    table.launch(1.);
    table.set_flipper(Side::Right, true);
    let mut events = Vec::new();
    for _ in 0..4 * TICKS_PER_SECOND {
        if let Some(hit) = table.tick() {
            events.push(hit);
        }
    }
    assert!(events.contains(&TableEvent::Target(Target {
        bank: TargetBank::RightHazard,
        spot: Spot::Top,
    })));
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, TableEvent::Reentry(_)))
            .count(),
        1
    );
    let pops = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                TableEvent::AttackBumper | TableEvent::SatelliteBumper | TableEvent::LaunchBumper
            )
        })
        .count();
    assert!((1..=3).contains(&pops));
    assert_eq!(
        table.status().mission,
        MissionStatus::Ready(Mission::ReentryTraining)
    );
    super::assert_on_face(&table, Side::Right);
}

#[test]
fn a_plunge_just_over_the_lip_can_score_the_far_rollover() {
    let mut t = Table::default();
    t.launch(0.426 / 0.85);
    let first = (0..2 * TICKS_PER_SECOND).find_map(|_| t.tick());
    assert_eq!(first, Some(TableEvent::Reentry(Spot::Bottom)));
    assert!(t.status().ball_save);
}

#[test]
fn a_free_ball_cannot_reenter_the_plunger_channel() {
    let (cx, cy) = LAUNCH_BEND;
    let inner = FIELD_WIDTH - cx;
    let flap = LAUNCH_RAIL[0].0;
    for ms in [
        0., 238., 421., 423., 450., 458.1, 529., 558., 587.5, 598.1, 610., 759., 780., 804., 831.,
        850.,
    ] {
        let mut table = Table::default();
        table.launch(ms / 1000. / 0.85);
        let mut cleared = false;
        for _ in 0..1800 {
            table.tick();
            if !table.is_live() {
                break;
            }
            cleared |= table.status().ball_save;
            let (x, y) = table.position();
            if !cleared || table.active_shot().is_some() || table.recovering() {
                continue;
            }
            assert!(
                x + RADIUS <= FIELD_WIDTH,
                "launch {ms} crossed at ({x}, {y})"
            );
            if y < cy && x >= flap {
                assert!(
                    (x - cx).hypot(y - cy) + RADIUS <= inner,
                    "launch {ms} entered bend at ({x}, {y})"
                );
            }
        }
        assert!(cleared);
    }
}
