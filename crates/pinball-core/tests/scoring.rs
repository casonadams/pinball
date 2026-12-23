mod support;
use pinball_core::{BallStatus, Run, Shot, SkillLevel, TICKS_PER_SECOND, Table, TableEvent};
use support::{complete_bank, shot_award};

#[test]
fn each_drain_awards_one_crash_bonus_and_the_last_ends_the_run() {
    let mut run = Run::default();
    for left in (1..=3).rev() {
        assert_eq!(run.status().ball, BallStatus::Ready(left));
        assert!(run.start_ball());
        assert!(!run.start_ball());
        run.hit(TableEvent::AttackBumper);
        let before = run.status().score;
        run.drain();
        run.drain();
        assert_eq!(run.status().score - before, 10_000);
        assert_eq!(run.status().crash_bonus, 10_000);
    }
    assert_eq!(run.status().ball, BallStatus::GameOver);
    assert_eq!(run.status().score, 31_500);
    assert!(!run.start_ball());
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score, 31_500);
}

#[test]
fn quick_deployment_drain_refeeds_without_awarding_a_crash_bonus() {
    for (charge, ball, bonus) in [
        (0.5, BallStatus::Ready(3), 0),
        (0.431 / 0.85, BallStatus::Ready(2), 10_000),
    ] {
        let mut table = Table::default();
        table.launch(charge);
        for _ in 0..1_000 {
            if !table.is_live() {
                break;
            }
            table.tick();
        }
        let status = table.status();
        assert_eq!(status.ball, ball);
        assert_eq!(status.crash_bonus, bonus);
        assert_eq!(status.redeployed, ball == BallStatus::Ready(3));
    }
}

#[test]
fn adjacent_pops_fire_independently_but_a_fast_return_needs_a_reset() {
    let mut table = Table::default();
    table.launch(0.506 / 0.85);
    let mut fired = vec![];
    for tick in 1..=198 {
        let before = table.status().score;
        if table.tick() == Some(TableEvent::AttackBumper) {
            assert_eq!(table.status().score, before + 500);
            let (x, y) = table.position();
            let lower = (x - 234.).hypot(y - 111.) < 23.;
            fired.push((tick, lower));
        } else {
            assert_eq!(table.status().score, before);
        }
        // The ball touches the upper bumper again after just seven ticks.
        if tick == 193 {
            let (x, y) = table.position();
            assert!((x - 214.).hypot(y - 62.) < 21.);
            assert_eq!(table.status().score, 1_500);
        }
    }
    assert_eq!(fired, [(182, true), (186, false), (190, true), (198, true)]);
}

#[test]
fn partial_launch_scores_when_it_returns_through_the_skill_exit() {
    let mut table = Table::default();
    table.launch(0.2);
    let mut saw_switch = false;
    let mut scored = false;
    for _ in 0..250 {
        table.tick();
        if table.skill_level() == Some(SkillLevel::Three) {
            saw_switch = true;
            assert_eq!(table.status().score, 0);
        }
        if table.status().skill_shot.is_some() {
            scored = true;
            break;
        }
    }
    assert!(saw_switch && scored);
    assert_eq!(table.status().skill_shot, Some(SkillLevel::Three));
    assert_eq!(table.status().score, 75_000);
}

#[test]
fn duplicate_skill_events_do_not_score_or_replace_the_award() {
    let mut run = Run::default();
    run.start_ball();
    run.hit(TableEvent::SkillShot(SkillLevel::Three));
    run.hit(TableEvent::SkillShot(SkillLevel::Five));
    assert_eq!(run.status().score, 75_000);
    assert_eq!(run.status().skill_shot, Some(SkillLevel::Three));
}

#[test]
fn fuel_chute_scores_with_the_multiplier_even_when_the_tank_is_full() {
    use pinball_core::TargetBank;

    let mut run = Run::default();
    run.start_ball();
    let full = run.status().fuel_seconds;
    complete_bank(&mut run, TargetBank::Multiplier);
    for _ in 0..TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().fuel_seconds, full - 1);

    for _ in 0..2 {
        let before = run.status().score;
        run.hit(TableEvent::Refuel(pinball_core::FuelRollover::Full));
        let after = run.status();
        assert_eq!(after.score - before, 1_000);
        assert_eq!(after.fuel_seconds, full);
    }
}

#[test]
fn partial_fuel_rollovers_raise_fuel_to_their_threshold_without_lowering_it() {
    use pinball_core::FuelRollover::*;

    for (level, seconds) in [
        (OneSixth, 6),
        (OneThird, 11),
        (Half, 17),
        (TwoThirds, 22),
        (FiveSixths, 28),
    ] {
        let mut run = Run::default();
        run.start_ball();
        let event = TableEvent::Refuel(level);
        run.hit(event);
        assert_eq!(run.status().fuel_seconds, 33);
        for _ in 0..33 * TICKS_PER_SECOND {
            run.tick();
        }
        let before = run.status().score;
        run.hit(event);
        assert_eq!(run.status().score - before, 500);
        assert_eq!(run.status().fuel_seconds, seconds);
    }
}

#[test]
fn the_first_skill_shot_refuels_but_duplicate_crossings_do_not() {
    let mut run = Run::default();
    run.start_ball();
    let full = run.status().fuel_seconds;
    let shot = TableEvent::SkillShot(SkillLevel::Three);
    for _ in 0..TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().fuel_seconds, full - 1);

    run.hit(shot);
    assert_eq!(run.status().fuel_seconds, full);

    for _ in 0..TICKS_PER_SECOND {
        run.tick();
    }
    run.hit(shot);
    assert_eq!(run.status().fuel_seconds, full - 1);
}

#[test]
fn skill_shot_arms_both_reflexes_and_a_duplicate_cannot_extend_them() {
    for (shot, ordinary, lit) in [
        (Shot::LaunchRamp, 5_000, 25_000),
        (Shot::Hyperspace, 10_000, 35_000),
    ] {
        for (ticks, expected) in [
            (5 * TICKS_PER_SECOND - 1, lit),
            (5 * TICKS_PER_SECOND, ordinary),
        ] {
            let mut run = Run::default();
            run.start_ball();
            run.hit(TableEvent::SkillShot(SkillLevel::Three));
            for _ in 0..ticks {
                run.tick();
            }
            let before = run.status();
            assert_eq!(before.ramp_reflex_lit, expected == lit);
            assert_eq!(before.hyperspace_reflex_lit, expected == lit);
            run.hit(TableEvent::SkillShot(SkillLevel::Five));
            run.hit(TableEvent::Shot(shot));
            assert_eq!(
                run.status().score - before.score,
                expected,
                "{shot:?} at tick {ticks}"
            );
        }
    }
}

#[test]
fn tilt_suppresses_score_until_next_ball_and_spaced_nudges_do_not_tilt() {
    let mut run = Run::default();
    run.start_ball();
    assert!(run.nudge());
    for _ in 0..2 * TICKS_PER_SECOND {
        run.tick();
    }
    assert!(run.nudge());
    assert!(run.nudge());
    assert!(!run.nudge());
    assert!(run.status().tilt_active());
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score, 0);
    run.drain();
    let next = run.status();
    assert_eq!(next.ball, BallStatus::Ready(2));
    assert!(next.tilted && !next.tilt_active());
    assert_eq!(next.crash_bonus, 0);
    run.start_ball();
    assert!(!run.status().tilted);
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score, 500);
}

#[test]
fn repeating_a_full_launch_can_save_each_ball_only_once() {
    let mut table = Table::default();
    use BallStatus::{GameOver, Ready};
    for (ball, saved) in [
        (Ready(3), true),
        (Ready(2), false),
        (Ready(2), true),
        (Ready(1), false),
        (Ready(1), true),
        (GameOver, false),
    ] {
        table.launch(1.0);
        let mut protected = false;
        for _ in 0..1_200 {
            table.tick();
            protected |= table.status().ball_save;
            if !table.is_live() {
                break;
            }
        }
        let status = table.status();
        assert_eq!(status.ball, ball);
        assert_eq!(protected, saved);
        assert_eq!(status.redeployed, saved);
        assert_eq!(status.crash_bonus, if saved { 0 } else { 10_000 });
    }
    assert_eq!(table.status().score, 130_500);
}

#[test]
fn ramp_reflex_replaces_multiplied_ramp_points_until_it_expires() {
    use pinball_core::TargetBank;
    let mut run = Run::default();
    run.start_ball();
    complete_bank(&mut run, TargetBank::Multiplier);
    assert_eq!(shot_award(&mut run, Shot::LaunchRamp), 10_000);
    run.hit(TableEvent::SkillShot(SkillLevel::One));
    for _ in 0..(5 * TICKS_PER_SECOND - 1) {
        run.tick();
    }
    assert_eq!(shot_award(&mut run, Shot::LaunchRamp), 25_000);
    run.tick();
    assert_eq!(shot_award(&mut run, Shot::LaunchRamp), 10_000);
}

#[test]
fn all_six_switches_are_reachable_with_the_plunger() {
    for (ms, level) in [
        (0, SkillLevel::One),
        (110, SkillLevel::Two),
        (200, SkillLevel::Three),
        (280, SkillLevel::Four),
        (350, SkillLevel::Five),
        (410, SkillLevel::Six),
    ] {
        let mut table = Table::default();
        table.launch(ms as f32 / 1_000.0 / 0.85);
        let award = (0..420).find_map(|_| {
            table.tick();
            table.status().skill_shot
        });
        assert_eq!(award, Some(level));
        assert_eq!(table.status().score, level.points());
    }
}

#[test]
fn a_saved_ball_cannot_collect_a_second_skill_award() {
    let mut table = Table::default();
    for (available, bonus) in [(true, 0), (false, 10_000), (true, 0)] {
        assert_eq!(table.status().skill_available, available);
        table.launch(0.2);
        let before = table.status().score;
        for _ in 0..500 {
            table.tick();
        }
        let after = table.status();
        assert!(!table.is_live());
        assert_eq!(
            after.score - before,
            bonus + if available { 75_000 } else { 0 }
        );
        assert_eq!(after.redeployed, available);
    }
}

#[test]
fn the_charge_preview_matches_the_award_on_both_sides_of_each_gate() {
    for ms in [
        0, 71, 72, 157, 158, 241, 242, 317, 318, 391, 392, 422, 423, 561, 850,
    ] {
        let strength = ms as f32 / 1000. / 0.85;
        let mut table = Table::default();
        table.launch(strength);
        for _ in 0..420 {
            table.tick();
            if table.status().ball_save {
                break;
            }
        }
        assert!(table.status().ball_save);
        assert_eq!(
            SkillLevel::for_charge(strength),
            table.status().skill_shot,
            "release at {ms} ms"
        );
    }
}

#[test]
fn the_crest_restores_fuel_on_the_last_tick_but_tilt_disables_it() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 1..33 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().fuel_seconds, 1);
    let mut tilt = run;
    let ramp = TableEvent::Shot(Shot::LaunchRamp);
    run.hit(ramp);
    run.tick();
    assert_eq!(run.status().fuel_seconds, 33);
    assert_eq!(run.status().score, 5_000);
    for _ in 0..3 {
        tilt.nudge();
    }
    tilt.hit(ramp);
    tilt.tick();
    assert!(tilt.status().tilt_active());
    assert_eq!(tilt.status().score, 0);
    assert!(tilt.status().out_of_fuel());
}
