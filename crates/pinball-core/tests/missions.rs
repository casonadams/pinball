use pinball_core::{
    Mission, MissionStatus, Run, Shot, Spot, TICKS_PER_SECOND, TableEvent, Target, TargetBank,
};

#[test]
fn target_practice_awards_only_the_eighth_bumper_hit() {
    let mut run = Run::default();
    run.start_ball();
    run.hit(target(TargetBank::Mission, Spot::Bottom));
    assert_eq!(
        run.status().mission,
        MissionStatus::Ready(Mission::TargetPractice)
    );
    run.hit(TableEvent::AttackBumper);
    assert_eq!(
        run.status().mission,
        MissionStatus::Ready(Mission::TargetPractice)
    );
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    assert_eq!(run.status().score, 11_500);
    for _ in 0..7 {
        run.hit(TableEvent::AttackBumper);
    }
    run.hit(TableEvent::Slingshot);
    assert_eq!(
        run.status().mission,
        MissionStatus::Active {
            mission: Mission::TargetPractice,
            remaining: 1
        }
    );
    let before = run.status().score;
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score, before + 500_500);
    assert_eq!(
        run.status().mission,
        MissionStatus::Complete {
            mission: Mission::TargetPractice,
            points: 500_000
        }
    );
    run.hit(TableEvent::AttackBumper);
    assert_eq!(run.status().score, before + 501_000);
}

#[test]
fn acceptance_shot_does_not_count_toward_training() {
    for (spot, mission, objective, base) in [
        (
            Spot::Top,
            Mission::LaunchTraining,
            TableEvent::Shot(Shot::LaunchRamp),
            5_000,
        ),
        (
            Spot::Middle,
            Mission::ReentryTraining,
            TableEvent::Reentry(Spot::Middle),
            2_000,
        ),
    ] {
        let mut run = Run::default();
        run.start_ball();
        run.hit(target(TargetBank::Mission, spot));
        run.hit(TableEvent::Shot(Shot::LaunchRamp));
        assert_eq!(
            run.status().mission,
            MissionStatus::Active {
                mission,
                remaining: 3
            }
        );
        run.hit(objective);
        run.hit(objective);
        let before = run.status().score;
        run.hit(objective);
        assert_eq!(run.status().score - before, base + 500_000);
        assert_eq!(
            run.status().mission,
            MissionStatus::Complete {
                mission,
                points: 500_000
            }
        );
    }
}

#[test]
fn science_requires_nine_distinct_targets_and_two_awards_promote() {
    let mut run = Run::default();
    run.start_ball();
    for (rank, cells) in [
        (pinball_core::Rank::Cadet, 9),
        (pinball_core::Rank::Ensign, 0),
    ] {
        for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
            run.hit(target(TargetBank::Mission, spot));
        }
        assert_eq!(run.status().mission, MissionStatus::Ready(Mission::Science));
        run.hit(TableEvent::Shot(Shot::LaunchRamp));
        for bank in [
            TargetBank::Booster,
            TargetBank::Medal,
            TargetBank::Multiplier,
        ] {
            for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
                let event = target(bank, spot);
                let before = run.status();
                run.hit(event);
                if bank == TargetBank::Multiplier && spot == Spot::Bottom {
                    assert_eq!(
                        run.status().score - before.score,
                        750_000 + 500 * before.multiplier
                    );
                    assert_eq!(
                        run.status().mission,
                        MissionStatus::Complete {
                            mission: Mission::Science,
                            points: 750_000
                        }
                    );
                } else {
                    let score = run.status().score;
                    run.hit(event);
                    assert_eq!(run.status().score, score);
                }
            }
        }
        assert_eq!(run.status().rank, rank);
        assert_eq!(run.status().rank_cells, cells);
    }
}

#[test]
fn fuel_expires_refills_and_drain_clears_the_mission() {
    let mut run = Run::default();
    run.start_ball();
    run.hit(target(TargetBank::Mission, Spot::Bottom));
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    for _ in 0..33 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().mission, MissionStatus::Expired);
    run.hit(target(TargetBank::Mission, Spot::Bottom));
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    assert_eq!(
        run.status().mission,
        MissionStatus::Ready(Mission::TargetPractice)
    );
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        run.hit(target(TargetBank::Fuel, spot));
    }
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    assert_eq!(run.status().fuel_seconds, 33);
    assert!(matches!(run.status().mission, MissionStatus::Active { .. }));
    run.drain();
    assert_eq!(run.status().mission, MissionStatus::Choose);
}

#[test]
fn an_expired_mission_points_to_fuel_then_back_to_the_selector() {
    let mut run = Run::default();
    run.start_ball();
    let selector = target(TargetBank::Mission, Spot::Bottom);
    let refuel = TableEvent::Refuel(pinball_core::FuelRollover::OneSixth);
    run.hit(selector);
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    for _ in 0..33 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().mission, MissionStatus::Expired);
    assert!(!run.guides(selector));
    assert!(run.guides(refuel));
    run.hit(refuel);
    assert_eq!(run.status().mission, MissionStatus::Choose);
    assert!(run.guides(selector));
    assert!(!run.guides(refuel));
}

#[test]
fn ball_selects_a_mission_at_the_target_bank_then_accepts_it_on_the_ramp() {
    let mut table = pinball_core::Table::default();
    table.launch(0.481);
    let mut selected = false;
    for tick in 0..420 {
        if tick == 194 {
            table.set_flipper(pinball_core::Side::Right, true);
        }
        table.tick();
        match table.status().mission {
            MissionStatus::Ready(Mission::TargetPractice) => selected = true,
            MissionStatus::Active {
                mission: Mission::TargetPractice,
                remaining,
            } => {
                assert!(selected);
                assert_eq!(remaining, 8);
                assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
                return;
            }
            _ => {}
        }
    }
    panic!("Target Practice did not start from table contacts");
}

fn target(bank: TargetBank, spot: Spot) -> TableEvent {
    TableEvent::Target(Target { bank, spot })
}

#[test]
fn next_hit_lamps_follow_the_objective_without_spending_a_hit() {
    let mut run = Run::default();
    let selector = target(TargetBank::Mission, Spot::Bottom);
    let ramp = TableEvent::Shot(Shot::LaunchRamp);
    assert!(run.guides(selector));
    run.start_ball();
    run.hit(selector);
    assert!(!run.guides(selector));
    assert!(run.guides(ramp));
    run.hit(ramp);
    assert!(!run.guides(ramp));
    assert!(run.guides(TableEvent::AttackBumper));
    assert!(run.guides(TableEvent::SatelliteBumper));
    assert!(!run.guides(TableEvent::LaunchBumper));
    for _ in 0..7 {
        run.hit(TableEvent::AttackBumper);
        assert!(run.guides(TableEvent::AttackBumper));
    }
    run.hit(TableEvent::AttackBumper);
    assert!(!run.guides(TableEvent::AttackBumper));
    assert!(run.guides(selector));
}

#[test]
fn a_spent_science_target_no_longer_has_a_guide_light() {
    let mut run = Run::default();
    run.start_ball();
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        run.hit(target(TargetBank::Mission, spot));
    }
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    let first = target(TargetBank::Booster, Spot::Top);
    assert!(run.guides(first));
    run.hit(first);
    assert!(!run.guides(first));
    assert!(run.guides(target(TargetBank::Booster, Spot::Bottom)));
}
