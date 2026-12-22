use Side::{Left, Right};
use pinball_core::{
    BallStatus, FuelRollover, GateTarget, Lane, Mission, MissionStatus, Rank, Shot, Side, Spot,
    Table, TableEvent, Target, TargetBank,
};

fn ticks(table: &mut Table, count: u32) {
    for _ in 0..count {
        table.tick();
    }
    assert_eq!(table.status().ball, BallStatus::Live(3));
}

fn shoot(table: &mut Table, side: Side, shot: Shot) {
    table.set_flipper(if side == Left { Right } else { Left }, false);
    table.set_flipper(side, false);
    ticks(table, if shot == Shot::LaunchRamp { 44 } else { 66 });
    table.set_flipper(side, true);
    ticks(table, 56);
    assert_eq!(table.active_shot(), Some(shot));
}

fn orbit_to_next_mission(table: &mut Table) {
    shoot(table, Right, Shot::Orbit);
    let gate = table.upcoming_gate().expect("Orbit gate");
    assert_eq!(gate.control, Left);
    table.set_flipper(Left, true);
    ticks(table, 600);
    assert!((table.position().0 - 81.).abs() < 1.);
}

fn hyper_to_fuel_and_bonus(table: &mut Table) {
    shoot(table, Left, Shot::Hyperspace);
    let gate = table.upcoming_gate().expect("Hyperspace gate");
    assert_eq!(gate.control, Right);
    table.set_flipper(Right, true);
    let mut contacts = Vec::new();
    for _ in 0..330 {
        if let Some(event) = table.tick() {
            contacts.push(event);
        }
    }
    assert!(
        contacts.starts_with(&[
            TableEvent::Refuel(FuelRollover::Full),
            TableEvent::Slingshot,
            TableEvent::Lane(Lane::Bonus),
        ]),
        "{contacts:?}"
    );
    assert!(!table.status().bonus_lane_lit);
    assert!(table.status().fuel_seconds >= 30);
    assert!((table.position().0 - 216.).abs() < 1.);
}

fn ramp(table: &mut Table) {
    shoot(table, Right, Shot::LaunchRamp);
    ticks(table, 220);
}

fn complete_practice() -> Table {
    let mut table = Table::default();
    table.set_flipper(Left, true);
    table.launch(1.);
    table.set_flipper(Left, false);
    table.set_flipper(Right, true);
    ticks(&mut table, 460);
    ramp(&mut table);
    for _ in 0..2 {
        shoot(&mut table, Right, Shot::Orbit);
        ticks(&mut table, 350);
    }
    assert!(matches!(
        table.status().mission,
        MissionStatus::Complete {
            mission: Mission::TargetPractice,
            ..
        }
    ));
    table
}

#[test]
fn a_single_ball_can_promote_and_start_an_ensign_mission() {
    let mut table = complete_practice();
    for (multiplier, cells) in [(2, 12), (3, 0)] {
        orbit_to_next_mission(&mut table);
        let ready = table.status();
        assert_eq!(ready.multiplier, multiplier);
        assert_eq!(ready.mission, MissionStatus::Ready(Mission::LaunchTraining));
        assert!(ready.bonus_lane_lit);
        hyper_to_fuel_and_bonus(&mut table);
        for _ in 0..4 {
            ramp(&mut table);
        }
        assert_eq!(table.status().rank_cells, cells);
        assert!(matches!(
            table.status().mission,
            MissionStatus::Complete {
                mission: Mission::LaunchTraining,
                ..
            }
        ));
    }
    assert_eq!(table.status().rank, Rank::Ensign);
    orbit_to_next_mission(&mut table);
    hyper_to_fuel_and_bonus(&mut table);
    ramp(&mut table);
    assert_eq!(
        table.status().mission,
        MissionStatus::Active {
            mission: Mission::BugHunt,
            remaining: 15
        }
    );
    assert!(table.status().score > 2_000_000);
}

fn science_targets(table: &Table, remaining: u8) {
    assert_eq!(
        table.status().mission,
        MissionStatus::Active {
            mission: Mission::Science,
            remaining,
        }
    );
}

fn orange(table: &mut Table) {
    shoot(table, Right, Shot::LaunchRamp);
    table.set_flipper(Left, true);
    table.set_flipper(Right, false);
    ticks(table, 550);
    assert!((table.position().0 - 81.).abs() < 1.);
}

fn late_science(mut table: Table) -> Table {
    orange(&mut table);
    assert_eq!(
        table.status().mission,
        MissionStatus::Ready(Mission::Science)
    );
    hyper_to_fuel_and_bonus(&mut table);
    ramp(&mut table);
    science_targets(&table, 9);
    let blue = Target {
        bank: TargetBank::Multiplier,
        spot: Spot::Top,
    };
    assert!(!table.status().target_down(blue));

    // Dropped targets let the next Orbit through the bank.
    for (divert, duration, remaining) in [(true, 560, 4), (false, 350, 3)] {
        assert!(table.status().guides_shot(Shot::Orbit));
        assert_eq!(
            table.status().suggested_gate(),
            divert.then_some(GateTarget::Multiplier)
        );
        shoot(&mut table, Right, Shot::Orbit);
        table.set_flipper(Left, divert);
        ticks(&mut table, duration);
        science_targets(&table, remaining);
        assert!(table.status().target_down(blue));
    }
    assert!(table.status().guides_shot(Shot::LaunchRamp));
    assert_eq!(table.status().suggested_gate(), Some(GateTarget::Mission));
    table
}

#[test]
fn ramp_reaches_the_last_science_drops_without_a_kickback() {
    let mut table = complete_practice();
    table.set_flipper(Right, false);
    ticks(&mut table, 53);
    table.set_flipper(Right, true);
    ticks(&mut table, 760);
    assert!(!table.status().lane_lit(TableEvent::Lane(Lane::Out(Right))));
    let mut table = late_science(table);
    orange(&mut table);
    science_targets(&table, 2);
    hyper_to_fuel_and_bonus(&mut table);
    assert_eq!(table.status().suggested_gate(), Some(GateTarget::Mission));
    orange(&mut table);
    science_complete(&table);
}

#[test]
fn the_kickback_and_a_cross_table_shot_can_also_finish_science() {
    let mut table = late_science(complete_practice());
    shoot(&mut table, Right, Shot::Orbit);
    table.set_flipper(Left, true);
    ticks(&mut table, 750);
    science_targets(&table, 2);
    assert!((table.position().0 - 81.).abs() < 1.);
    assert!(!table.status().lane_lit(TableEvent::Lane(Lane::Out(Right))));

    // Just before the purple mark, cross the table to the two last drops.
    table.set_flipper(Left, false);
    ticks(&mut table, 62);
    table.set_flipper(Left, true);
    ticks(&mut table, 330);
    science_complete(&table);
    assert!((table.position().0 - 216.).abs() < 1.);
}

fn science_complete(table: &Table) {
    assert_eq!(
        table.status().mission,
        MissionStatus::Complete {
            mission: Mission::Science,
            points: 750_000,
        }
    );
    assert_eq!(table.status().rank_cells, 15);
    assert!(!table.status().target_down(Target {
        bank: TargetBank::Multiplier,
        spot: Spot::Top,
    }));
}
