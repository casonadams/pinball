mod support;

#[path = "bonuses/lanes.rs"]
mod lanes;
#[path = "bonuses/links.rs"]
mod links;

use pinball_core::{
    BallReturn, BallStatus, HyperspaceAward, Lane, Run, Shot, Spot, TICKS_PER_SECOND, TableEvent,
    Target, TargetBank,
};
use support::{complete_bank, shot_award};

#[test]
fn replay_is_spent_before_extra_ball_and_neither_consumes_a_regular_ball() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 0..4 {
        run.hit(TableEvent::Shot(Shot::Hyperspace));
    }
    assert!(run.status().extra_ball_lit);
    assert_eq!(run.status().extra_balls, 0);
    run.hit(TableEvent::Lane(Lane::Out(pinball_core::Side::Left)));
    assert_eq!(run.status().extra_balls, 1);
    run.hit(TableEvent::Target(Target {
        bank: TargetBank::Destination,
        spot: Spot::Top,
    }));
    run.hit(TableEvent::Shot(Shot::YellowWormhole));
    assert!(run.status().replay);
    run.drain();
    assert_eq!(run.status().ball, BallStatus::Ready(3));
    assert_eq!(run.status().ball_return, Some(BallReturn::Replay));
    assert_eq!(run.status().extra_balls, 1);
    run.start_ball();
    run.drain();
    assert_eq!(run.status().ball, BallStatus::Ready(3));
    assert_eq!(run.status().ball_return, Some(BallReturn::Extra));
    assert_eq!(run.status().extra_balls, 0);
    run.start_ball();
    run.drain();
    assert_eq!(run.status().ball, BallStatus::Ready(2));
}

#[test]
fn booster_bank_enables_jackpot_growth_and_hyperspace_resets_the_pot() {
    for (banks, expected) in [(0, 20_000), (2, 31_000)] {
        let mut run = Run::default();
        run.start_ball();
        for _ in 0..banks {
            complete_bank(&mut run, TargetBank::Booster);
        }
        assert_eq!(run.status().jackpot_building, banks == 2);
        run.hit(TableEvent::AttackBumper);
        let jackpot = |run: &mut Run| {
            let first = shot_award(run, Shot::Hyperspace);
            assert_eq!(run.status().next_hyperspace, HyperspaceAward::Jackpot);
            let pot = run.status().jackpot;
            let second = shot_award(run, Shot::Hyperspace);
            assert_eq!(second, pot + 25_000);
            assert_eq!(run.status().jackpot, 20_000);
            (first, second)
        };
        assert_eq!(jackpot(&mut run), (10_000, expected + 25_000));
        run.drain();
        run.start_ball();
        assert_eq!(jackpot(&mut run), (10_000, 45_000));
    }
}

#[test]
fn hyperspace_reflex_stacks_with_the_ladder_without_multiplying() {
    for (ticks, reflex) in [
        (5 * TICKS_PER_SECOND - 1, 25_000),
        (5 * TICKS_PER_SECOND, 0),
    ] {
        let mut run = Run::default();
        run.start_ball();
        complete_bank(&mut run, TargetBank::Multiplier);
        assert_eq!(run.status().hyperspace_points(), 20_000);
        assert_eq!(shot_award(&mut run, Shot::Hyperspace), 20_000);
        for _ in 0..ticks {
            run.tick();
        }
        assert_eq!(run.status().hyperspace_points(), 20_000);
        assert_eq!(shot_award(&mut run, Shot::Hyperspace), 20_000 + reflex);
        assert_eq!(run.status().hyperspace_points(), 40_000);
        assert_eq!(shot_award(&mut run, Shot::Hyperspace), 40_000 + 25_000);
    }
}

#[test]
fn four_booster_banks_hold_the_settled_bonus_for_one_more_ball() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 0..4 {
        complete_bank(&mut run, TargetBank::Booster);
    }
    assert_eq!(run.status().banked_bonus, 2_000);
    for (award, bank) in [(12_000, 2_000), (12_000, 0), (10_000, 0)] {
        let before = run.status().score;
        run.drain();
        let after = run.status();
        assert_eq!(after.score - before, award);
        assert_eq!(after.banked_bonus, bank);
        run.start_ball();
    }
}

#[test]
fn a_wormhole_spends_the_destination_light_on_either_outcome() {
    for (entered, points, replay) in [
        (Shot::RedWormhole, 5_000, true),
        (Shot::GreenWormhole, 7_500, false),
    ] {
        let mut run = Run::default();
        run.start_ball();
        run.hit(TableEvent::Target(Target {
            bank: TargetBank::Destination,
            spot: Spot::Middle,
        }));
        let before = run.status().score;
        run.hit(TableEvent::Shot(Shot::BlackHole));
        assert_eq!(run.status().wormhole_destination, Some(Shot::RedWormhole));
        run.hit(TableEvent::Shot(entered));
        assert_eq!(run.status().score - before, 20_000 + points);
        assert_eq!(run.status().wormhole_destination, None);
        assert_eq!(run.status().replay, replay);

        let before = run.status().score;
        run.hit(TableEvent::Shot(Shot::RedWormhole));
        assert_eq!(run.status().score - before, 2_500);
        assert_eq!(run.status().replay, replay);
    }
}

#[test]
fn three_medals_award_an_extra_ball() {
    let mut run = Run::default();
    run.start_ball();
    for (cycle, points) in [14_500, 54_500, 4_500].into_iter().enumerate() {
        let before = run.status().score;
        for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
            run.hit(TableEvent::Target(Target {
                bank: TargetBank::Medal,
                spot,
            }));
        }
        assert_eq!(run.status().score - before, points);
        assert_eq!(run.status().extra_balls, u8::from(cycle == 2));
    }
}

#[test]
fn fifth_hyperspace_shot_lights_a_single_gravity_well_award() {
    let mut run = Run::default();
    run.start_ball();
    let well = TableEvent::Shot(Shot::GravityWell);
    run.hit(well);
    assert_eq!(run.status().score, 0);
    for _ in 0..4 {
        run.hit(TableEvent::Shot(Shot::Hyperspace));
    }
    let before = run.status().score;
    assert!(!run.status().gravity_well);
    run.hit(TableEvent::Shot(Shot::Hyperspace));
    assert!(run.status().gravity_well);
    assert_eq!(run.status().score - before, 175_000);
    assert_eq!(run.status().multiplier, 1);

    let mut after_drain = run;
    after_drain.drain();
    assert!(!after_drain.status().gravity_well);

    let before = run.status().score;
    run.hit(well);
    run.hit(well);
    assert!(!run.status().gravity_well);
    assert_eq!(run.status().score - before, 50_000);
    let before = run.status().score;
    run.hit(TableEvent::Shot(Shot::Hyperspace));
    assert_eq!(run.status().score - before, 35_000);
}

#[test]
fn hyperspace_post_and_outlane_award_expire_independently() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 0..3 {
        run.hit(TableEvent::Shot(Shot::Hyperspace));
    }
    assert!(run.status().center_post);
    run.hit(TableEvent::Shot(Shot::Hyperspace));
    assert!(run.status().extra_ball_lit);
    for _ in 0..10 * TICKS_PER_SECOND {
        run.tick();
    }
    assert!(!run.status().center_post);
    assert!(run.status().extra_ball_lit);
    for _ in 0..50 * TICKS_PER_SECOND {
        run.tick();
    }
    let outlane = TableEvent::Lane(Lane::Out(pinball_core::Side::Right));
    run.hit(outlane);
    assert!(!run.status().extra_ball_lit);
    assert_eq!(run.status().extra_balls, 0);
}

#[test]
fn lit_extra_ball_is_collected_once_by_either_outlane() {
    for side in [pinball_core::Side::Left, pinball_core::Side::Right] {
        let mut run = Run::default();
        run.start_ball();
        for _ in 0..4 {
            run.hit(TableEvent::Shot(Shot::Hyperspace));
        }
        for _ in 0..2 {
            run.hit(TableEvent::Lane(Lane::Out(side)));
        }
        assert!(!run.status().extra_ball_lit);
        assert_eq!(run.status().extra_balls, 1);
    }
}

#[test]
fn launch_lanes_upgrade_only_the_launch_bumper() {
    let mut run = Run::default();
    run.start_ball();
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        run.hit(TableEvent::Lane(Lane::Launch(spot)));
    }
    let before = run.status().score;
    run.hit(TableEvent::LaunchBumper);
    assert_eq!(run.status().score - before, 1_000);
    let before = run.status().score;
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score - before, 500);
}

#[test]
fn replay_only_saves_the_last_ball_before_its_window_expires() {
    for (elapsed, expected) in [
        (4 * TICKS_PER_SECOND - 1, BallStatus::Ready(1)),
        (4 * TICKS_PER_SECOND, BallStatus::GameOver),
    ] {
        let mut run = Run::default();
        for _ in 0..2 {
            run.start_ball();
            run.drain();
        }
        run.start_ball();
        run.hit(TableEvent::Target(Target {
            bank: TargetBank::Destination,
            spot: Spot::Top,
        }));
        run.hit(TableEvent::Shot(Shot::YellowWormhole));
        for _ in 0..elapsed {
            run.tick();
        }
        run.drain();
        assert_eq!(run.status().ball, expected);
        assert_eq!(
            run.status().crash_bonus,
            if expected == BallStatus::GameOver {
                10_000
            } else {
                0
            }
        );
    }
}

#[test]
fn distinct_reentry_lanes_upgrade_bumpers_until_the_timer_expires() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 0..3 {
        run.hit(TableEvent::Reentry(Spot::Top));
    }
    assert_eq!(run.status().attack_level, 0);
    for lane in [Spot::Middle, Spot::Bottom] {
        run.hit(TableEvent::Reentry(lane));
    }
    let before = run.status().score;
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score - before, 1_000);
    for _ in 0..60 * TICKS_PER_SECOND {
        run.tick();
    }
    let before = run.status().score;
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score - before, 500);
}

#[test]
fn multiplier_decays_and_ball_bonus_settles_once() {
    let mut run = Run::default();
    run.start_ball();
    complete_bank(&mut run, TargetBank::Multiplier);
    assert_eq!(run.status().multiplier, 2);
    let previous = run.status().score;
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score - previous, 1_000);
    for _ in 0..30 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().multiplier, 1);
    let pre_drain = run.status().score;
    run.drain();
    run.drain();
    assert_eq!(run.status().score - pre_drain, 10_000);
}

#[test]
fn a_mission_lights_one_bonus_lane_collection_and_refuels_on_crossing() {
    let mut run = Run::default();
    run.start_ball();
    for _ in 0..3 {
        complete_bank(&mut run, TargetBank::Booster);
    }
    complete_bank(&mut run, TargetBank::Multiplier);
    run.hit(TableEvent::Target(Target {
        bank: TargetBank::Mission,
        spot: Spot::Bottom,
    }));
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    assert!(!run.status().bonus_lane_lit);
    for _ in 0..8 {
        run.hit(TableEvent::AttackBumper);
    }
    for _ in 0..TICKS_PER_SECOND {
        run.tick();
    }
    let before = run.status();
    assert!(before.bonus_lane_lit);
    assert_eq!(before.multiplier, 2);
    assert_eq!(before.fuel_seconds, 32);

    run.hit(TableEvent::Lane(Lane::Bonus));
    let collected = run.status();
    assert_eq!(collected.score - before.score, 10_000 + before.banked_bonus);
    assert_eq!(collected.banked_bonus, before.banked_bonus);
    assert_eq!(collected.fuel_seconds, 33);
    assert!(!collected.bonus_lane_lit);

    run.hit(TableEvent::Lane(Lane::Bonus));
    assert_eq!(run.status().score - collected.score, 20_000);
    assert!(!run.status().bonus_lane_lit);
}

#[test]
fn hyperspace_preview_follows_each_award_and_counts_back_after_a_minute() {
    let mut run = Run::default();
    run.start_ball();
    for award in HyperspaceAward::LADDER {
        assert_eq!(run.status().next_hyperspace, award);
        shot_award(&mut run, Shot::Hyperspace);
    }
    assert_eq!(run.status().next_hyperspace, HyperspaceAward::Points);
    shot_award(&mut run, Shot::Hyperspace);
    for _ in 1..60 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().next_hyperspace, HyperspaceAward::Jackpot);
    run.tick();
    assert_eq!(run.status().next_hyperspace, HyperspaceAward::Points);
}

#[test]
fn multiplier_lamps_count_only_newly_dropped_targets() {
    let mut run = Run::default();
    run.start_ball();
    for (spot, lamps) in [
        (Spot::Top, 1),
        (Spot::Top, 1),
        (Spot::Bottom, 2),
        (Spot::Middle, 0),
    ] {
        run.hit(TableEvent::Target(Target {
            bank: TargetBank::Multiplier,
            spot,
        }));
        assert_eq!(run.status().multiplier_targets, lamps);
    }
    assert_eq!(run.status().multiplier, 2);
}
