use super::{catch_at_pivot, shoot_from_catch, target};
use pinball_core::{
    BallReturn, BallStatus, Lane, Mission, MissionStatus, Run, Shot, Side, Spot, TICKS_PER_SECOND,
    Table, TableEvent as E, Target, TargetBank as Bank,
};

fn release_and_drain(table: &mut Table) {
    table.set_flipper(Side::Left, false);
    table.set_flipper(Side::Right, false);
    for _ in 0..1_000 {
        table.tick();
        if !table.is_live() {
            return;
        }
    }
    panic!("Missed the drain at {:?}", table.position());
}

#[test]
fn a_real_relaunch_keeps_the_lit_choice_until_the_player_can_shoot() {
    let mut table = Table::default();
    table.set_flipper(Side::Left, true);
    table.launch(1.);
    catch_at_pivot(&mut table, Side::Left);
    let choice = MissionStatus::Ready(Mission::TargetPractice);
    assert_eq!(table.status().mission, choice);
    release_and_drain(&mut table);
    assert_eq!(table.status().mission, choice);
    assert_eq!(
        table.status().pending_mission(),
        Some(Mission::TargetPractice)
    );
    assert!(!table.status().out_of_fuel());
    assert!(table.guides(E::Shot(Shot::LaunchRamp)));
    assert!(!table.guides(target(Bank::Fuel, Spot::Middle)));

    // The standard unsteered serve normally selects Re-entry Training.
    table.launch(1.);
    table.set_flipper(Side::Right, true);
    catch_at_pivot(&mut table, Side::Right);
    assert_eq!(table.status().mission, choice);
    // After the catch, a deliberate shot can still select another mission.
    let mut change = table;
    change.set_flipper(Side::Right, false);
    for _ in 0..64 {
        change.tick();
    }
    change.set_flipper(Side::Right, true);
    assert!((0..80).any(|_| {
        change.tick();
        change.status().mission == MissionStatus::Ready(Mission::ReentryTraining)
    }));
    shoot_from_catch(&mut table, Shot::LaunchRamp);
    assert_eq!(
        table.status().mission,
        MissionStatus::Active {
            mission: Mission::TargetPractice,
            remaining: 8,
        }
    );
}

#[test]
fn the_next_ball_finishes_reentry_from_the_same_orbit_count() {
    let mut table = Table::default();
    table.launch(1.);
    table.set_flipper(Side::Right, true);
    catch_at_pivot(&mut table, Side::Right);
    shoot_from_catch(&mut table, Shot::LaunchRamp);
    shoot_from_catch(&mut table, Shot::Orbit);
    let progress = MissionStatus::Active {
        mission: Mission::ReentryTraining,
        remaining: 2,
    };
    assert_eq!(table.status().mission, progress);
    release_and_drain(&mut table);
    assert_eq!(table.status().ball, BallStatus::Ready(2));
    assert_eq!(table.status().mission, progress);
    assert_eq!(
        table.status().pending_mission(),
        Some(Mission::ReentryTraining)
    );
    assert!(table.guides(E::Shot(Shot::Orbit)));
    assert_eq!(table.status().combo.count(), 0);

    // The automatic save on a weak launch must keep the mission, too.
    table.launch(0.5);
    release_and_drain(&mut table);
    assert_eq!(table.status().ball_return, Some(BallReturn::Save));
    assert_eq!(table.status().ball, BallStatus::Ready(2));
    assert_eq!(table.status().mission, progress);

    table.launch(1.);
    assert_eq!(table.status().mission, progress);
    assert_eq!(table.status().pending_mission(), None);
    table.set_flipper(Side::Right, true);
    // The launch itself crosses one upper lane. That real hit now counts.
    let lanes = (0..560)
        .filter(|_| matches!(table.tick(), Some(E::Reentry(_))))
        .count();
    assert_eq!(lanes, 1);
    assert_eq!(
        table.status().mission,
        MissionStatus::Active {
            mission: Mission::ReentryTraining,
            remaining: 1,
        }
    );
    shoot_from_catch(&mut table, Shot::Orbit);
    assert_eq!(
        table.status().mission,
        MissionStatus::Complete {
            mission: Mission::ReentryTraining,
            points: 500_000,
        }
    );
    release_and_drain(&mut table);
    assert_eq!(table.status().mission, MissionStatus::Choose);
    assert_eq!(table.status().rank_cells, 6);
}

fn seven_hits() -> Run {
    let mut run = Run::default();
    run.start_ball();
    run.hit(target(Bank::Mission, Spot::Bottom));
    run.hit(E::Shot(Shot::LaunchRamp));
    for _ in 0..7 {
        run.hit(E::AttackBumper);
    }
    run
}

#[test]
fn replay_extra_and_regular_balls_keep_seven_hits_without_another_start_award() {
    let mut run = seven_hits();
    for _ in 0..4 {
        run.hit(E::Shot(Shot::Hyperspace));
    }
    run.hit(E::Lane(Lane::Out(Side::Left)));
    run.hit(target(Bank::Destination, Spot::Top));
    run.hit(E::Shot(Shot::YellowWormhole));
    for outcome in [Some(BallReturn::Replay), Some(BallReturn::Extra), None] {
        run.drain();
        assert_eq!(run.status().ball_return, outcome);
        let before = run.status().score;
        for _ in 0..60 * TICKS_PER_SECOND {
            run.tick();
        }
        assert!(run.start_ball());
        assert_eq!(run.status().score, before);
        assert_eq!(run.status().fuel_seconds, 33);
        run.hit(target(Bank::Mission, Spot::Middle));
        run.hit(E::Shot(Shot::LaunchRamp));
        assert_eq!(run.status().score - before, 6_000);
        assert_eq!(
            run.status().mission,
            MissionStatus::Active {
                mission: Mission::TargetPractice,
                remaining: 1,
            }
        );
    }
    let before = run.status().score;
    run.hit(E::AttackBumper);
    assert_eq!(run.status().score - before, 500_500);
    assert_eq!(run.status().rank_cells, 6);
}

#[test]
fn only_unfinished_work_survives_a_drain_and_game_over_ends_it() {
    let mut run = seven_hits();
    for _ in 0..3 {
        run.drain();
        run.start_ball();
    }
    assert_eq!(run.status().ball, BallStatus::GameOver);
    assert_eq!(run.status().mission, MissionStatus::Choose);
    assert_eq!(run.status().pending_mission(), None);
    assert!(!run.guides(E::AttackBumper));
    for tilt in [false, true] {
        let mut run = seven_hits();
        if tilt {
            for _ in 0..3 {
                run.nudge();
            }
        } else {
            for _ in 0..33 * TICKS_PER_SECOND {
                run.tick();
            }
        }
        assert_eq!(run.status().mission, MissionStatus::Expired);
        assert_eq!(run.status().out_of_fuel(), !tilt);
        run.drain();
        assert!(run.start_ball());
        assert_eq!(run.status().mission, MissionStatus::Choose);
    }
}

#[test]
fn lowered_science_plates_stay_open_and_cannot_count_twice() {
    let mut run = Run::default();
    run.start_ball();
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        run.hit(target(Bank::Mission, spot));
    }
    run.hit(E::Shot(Shot::LaunchRamp));
    let plate = Target {
        bank: Bank::Multiplier,
        spot: Spot::Middle,
    };
    run.hit(E::Target(plate));
    run.drain();
    assert!(run.status().target_down(plate));
    assert!(!run.guides(E::Target(plate)));
    assert!(run.guides(target(Bank::Multiplier, Spot::Top)));
    run.start_ball();
    run.hit(E::Target(plate));
    assert_eq!(
        run.status().mission,
        MissionStatus::Active {
            mission: Mission::Science,
            remaining: 8,
        }
    );
}
