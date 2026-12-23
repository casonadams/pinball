#[path = "missions/rally.rs"]
mod rally;
#[path = "missions/resume.rs"]
mod resume;

use pinball_core::{
    Mission, MissionGoal, MissionStatus, Run, Shot, Spot, TICKS_PER_SECOND, TableEvent, Target,
    TargetBank,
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
fn a_fresh_selection_on_empty_can_refill_and_start_on_the_same_crest() {
    let mut run = Run::default();
    run.start_ball();
    run.hit(target(TargetBank::Mission, Spot::Bottom));
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    for _ in 0..33 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(run.status().mission, MissionStatus::Expired);
    run.hit(target(TargetBank::Mission, Spot::Bottom));
    assert_eq!(
        run.status().mission,
        MissionStatus::Ready(Mission::TargetPractice)
    );
    assert!(run.status().out_of_fuel());
    assert!(run.status().guides_shot(Shot::LaunchRamp));
    let score = run.status().score;
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    assert_eq!(run.status().fuel_seconds, 33);
    assert_eq!(run.status().score - score, 10_000);
    assert_eq!(
        run.status().mission,
        MissionStatus::Active {
            mission: Mission::TargetPractice,
            remaining: 8
        }
    );
}

#[test]
fn an_expired_mission_points_to_the_ramp_and_stays_over_after_either_refill() {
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
    assert_eq!(run.status().goal(), None);
    assert!(!run.guides(selector));
    assert!(!run.guides(refuel));
    let ramp = TableEvent::Shot(Shot::LaunchRamp);
    assert!(run.guides(ramp));
    for shot in [ramp, refuel] {
        let mut retry = run;
        retry.hit(shot);
        assert_eq!(retry.status().mission, MissionStatus::Choose);
        assert!(retry.guides(selector));
        assert!(!retry.guides(ramp));
    }
}

#[test]
fn ball_selects_a_mission_at_the_target_bank_then_accepts_it_on_the_ramp() {
    let mut table = pinball_core::Table::default();
    table.launch(0.507 / 0.85);
    table.set_flipper(pinball_core::Side::Right, true);
    let mut selected = false;
    for tick in 0..560 {
        match tick {
            400 => table.set_flipper(pinball_core::Side::Right, false),
            464 => table.set_flipper(pinball_core::Side::Right, true),
            _ => {}
        }
        table.tick();
        match table.status().mission {
            MissionStatus::Ready(Mission::TargetPractice) => {
                selected = true;
                assert_eq!(table.status().goal(), None);
            }
            MissionStatus::Active {
                mission: Mission::TargetPractice,
                remaining,
            } => {
                assert!(selected);
                assert_eq!(remaining, 8);
                assert_eq!(table.status().goal(), Some(MissionGoal::Bump));
                assert!(table.status().guides_shot(Shot::Orbit));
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

#[test]
fn three_played_cadet_missions_promote_to_ensign_without_nudging() {
    use pinball_core::{Rank, Side, Table};

    let mut table = Table::default();
    for (aim, mission, strokes, cells) in [
        (Some(Side::Left), Mission::TargetPractice, 2, 6),
        (None, Mission::ReentryTraining, 3, 12),
        (Some(Side::Right), Mission::LaunchTraining, 3, 0),
    ] {
        if let Some(side) = aim {
            table.set_flipper(side, true);
        }
        assert_eq!(table.status().rank.opening(table.launch_aim()), mission);
        table.launch(1.0);
        assert_eq!(table.status().mission, MissionStatus::Choose);
        let side = aim.unwrap_or(Side::Right);
        table.set_flipper(side, true);
        catch_at_pivot(&mut table, side);
        assert_eq!(table.status().mission, MissionStatus::Ready(mission));

        // Roll down the middle of the arm to start, then catch the return.
        shoot_from_catch(&mut table, Shot::LaunchRamp);
        assert!(matches!(table.status().mission,
            MissionStatus::Active { mission: current, .. } if current == mission));
        let shot = if mission == Mission::LaunchTraining {
            Shot::LaunchRamp
        } else {
            Shot::Orbit
        };
        for _ in 0..strokes {
            shoot_from_catch(&mut table, shot);
        }
        let status = table.status();
        assert_eq!(
            status.mission,
            MissionStatus::Complete {
                mission,
                points: 500_000
            }
        );
        assert_eq!(status.rank_cells, cells);
        assert!(status.bonus_lane_lit && !status.tilted);
        table.set_flipper(Side::Right, false);
        for _ in 0..180 {
            table.tick();
        }
        assert!(!table.is_live());
    }
    assert_eq!(table.status().rank, Rank::Ensign);
    assert!(table.status().score > 1_500_000);
}

fn catch_at_pivot(table: &mut pinball_core::Table, side: pinball_core::Side) {
    for _ in 0..560 {
        table.tick();
    }
    let (x, y) = table.position();
    let bat = table.flippers()[side as usize];
    assert!(table.is_live() && bat.raised && y < bat.pivot.1);
    assert_eq!(x, bat.pivot.0, "missed {side:?} catch at ({x}, {y})");
    table.tick();
    assert_eq!(table.position(), (x, y), "still rolling");
}

fn shoot_from_catch(table: &mut pinball_core::Table, shot: Shot) {
    use pinball_core::Side;

    let side = if table.position().0 < pinball_core::CENTER_X {
        Side::Left
    } else {
        Side::Right
    };
    table.set_flipper(side, false);
    let roll = if shot == Shot::LaunchRamp { 64 } else { 81 };
    for _ in 0..roll {
        table.tick();
    }
    table.set_flipper(side, true);
    assert!(
        (0..60).any(|_| {
            table.tick();
            table.active_shot() == Some(shot)
        }),
        "missed {shot:?}"
    );
    table.set_flipper(Side::Right, true);
    table.set_flipper(Side::Left, false);
    catch_at_pivot(table, Side::Right);
}
