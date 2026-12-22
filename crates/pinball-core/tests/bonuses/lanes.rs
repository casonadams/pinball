use pinball_core::{
    Lane, Run, Shot, Side, Spot, TICKS_PER_SECOND, Table, TableEvent, Target, TargetBank,
};

fn switches(spot: Spot) -> [TableEvent; 2] {
    [
        TableEvent::Reentry(spot),
        TableEvent::Lane(Lane::Launch(spot)),
    ]
}

#[test]
fn rotating_both_banks_scores_only_on_crossing_and_the_upgrade_expires() {
    let mut run = Run::default();
    run.start_ball();
    for event in switches(Spot::Top) {
        run.hit(event);
    }
    let before = run.status().score;
    for (side, active) in [
        (Side::Left, Spot::Bottom),
        (Side::Right, Spot::Top),
        (Side::Right, Spot::Middle),
    ] {
        run.shift_lanes(side);
        for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
            for event in switches(spot) {
                assert_eq!(run.status().lane_lit(event), spot == active);
            }
        }
        assert_eq!(run.status().score, before);
    }
    for event in switches(Spot::Top) {
        run.hit(event);
    }
    run.shift_lanes(Side::Right);
    assert_eq!(run.status().attack_level, 0);
    assert_eq!(run.status().launch_level, 0);
    for event in switches(Spot::Top) {
        run.hit(event);
    }
    let award = run.status();
    assert_eq!((award.attack_level, award.launch_level), (1, 1));
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        assert!(switches(spot).iter().all(|&event| !award.lane_lit(event)));
    }
    for _ in 0..60 * TICKS_PER_SECOND {
        run.tick();
    }
    assert_eq!(
        (run.status().attack_level, run.status().launch_level),
        (0, 0)
    );
}

#[test]
fn holding_the_bat_does_not_keep_shifting_the_orbit_rollover() {
    let mut table = Table::default();
    table.launch(0.);
    for _ in 0..265 {
        table.tick();
    }
    table.set_flipper(Side::Right, true);
    for _ in 0..120 {
        table.tick();
        table.set_flipper(Side::Right, true);
    }
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    table.set_flipper(Side::Right, false);
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    table.set_flipper(Side::Right, true);
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Middle)));
    table.set_flipper(Side::Left, true);
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Top)));
}

#[test]
fn moving_an_insert_never_advances_a_mission_or_works_during_tilt() {
    let mut run = Run::default();
    run.start_ball();
    run.hit(TableEvent::Target(Target {
        bank: TargetBank::Mission,
        spot: Spot::Middle,
    }));
    run.hit(TableEvent::Shot(Shot::LaunchRamp));
    run.hit(TableEvent::Reentry(Spot::Middle));
    let mission = run.status().mission;
    run.shift_lanes(Side::Left);
    assert_eq!(run.status().mission, mission);
    assert!(run.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    for _ in 0..3 {
        run.nudge();
    }
    run.shift_lanes(Side::Right);
    assert!(run.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    run.drain();
    assert!(!run.status().lane_lit(TableEvent::Reentry(Spot::Top)));
}
