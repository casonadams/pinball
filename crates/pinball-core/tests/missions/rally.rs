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
    ticks(table, if shot == Shot::LaunchRamp { 64 } else { 81 });
    table.set_flipper(side, true);
    ticks(table, 56);
    assert_eq!(table.active_shot(), Some(shot));
}

fn transfer_to_left(table: &mut Table, target: GateTarget) {
    shoot(table, Right, target.shot());
    table.set_flipper(Left, true);
    if target == GateTarget::Mission {
        table.set_flipper(Right, false);
    }
    ticks(table, 12);
    let gate = table.upcoming_gate().expect("bank gate");
    assert_eq!(gate.control, Left);
    assert!(gate.open && gate.target == target);
    ticks(
        table,
        if target == GateTarget::Mission {
            598
        } else {
            368
        },
    );
    assert_eq!(table.position().0, table.flippers()[0].pivot.0);
}

fn hyper_to_fuel_and_bonus(table: &mut Table) {
    shoot(table, Left, Shot::Hyperspace);
    let gate = table.upcoming_gate().expect("Hyperspace gate");
    assert_eq!(gate.control, Right);
    table.set_flipper(Right, true);
    let mut contacts = Vec::new();
    for _ in 0..250 {
        if let Some(event) = table.tick() {
            contacts.push(event);
        }
    }
    assert!(
        contacts.starts_with(&[
            TableEvent::Shot(Shot::Hyperspace),
            TableEvent::Refuel(FuelRollover::Full),
            TableEvent::Lane(Lane::Bonus),
        ]),
        "{contacts:?}"
    );
    assert!(!table.status().bonus_lane_lit);
    assert!(table.status().fuel_seconds >= 30);
    assert_eq!(table.position().0, table.flippers()[1].pivot.0);
}

fn ramp(table: &mut Table) {
    shoot(table, Right, Shot::LaunchRamp);
    ticks(table, 326);
}

fn complete_practice() -> Table {
    let mut table = Table::default();
    table.set_flipper(Left, true);
    table.launch(1.);
    ticks(&mut table, 460);
    shoot(&mut table, Left, Shot::LaunchRamp);
    table.set_flipper(Left, false);
    table.set_flipper(Right, true);
    ticks(&mut table, 326);
    for _ in 0..2 {
        shoot(&mut table, Right, Shot::Orbit);
        ticks(&mut table, 520);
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
fn a_lit_well_leaves_the_tip_shot_open_and_releases_a_center_shot() {
    let mut table = complete_practice();
    for _ in 0..5 {
        assert!(!table.status().gravity_well);
        transfer_to_left(&mut table, GateTarget::Multiplier);
        hyper_to_fuel_and_bonus(&mut table);
    }
    assert!(table.status().gravity_well);
    let mut tip = table;
    shoot(&mut tip, Right, Shot::Orbit);
    ticks(&mut tip, 520);
    assert!(tip.status().gravity_well);
    assert_eq!(tip.position().0, tip.flippers()[1].pivot.0);

    table.set_flipper(Left, false);
    table.set_flipper(Right, false);
    ticks(&mut table, 64);
    table.set_flipper(Right, true);
    let mut awards = vec![];
    for _ in 0..400 {
        if let Some(TableEvent::Shot(shot)) = table.tick() {
            awards.push(shot);
        }
    }
    assert_eq!(awards, [Shot::GravityWell]);
    assert!(!table.status().gravity_well);
    assert_eq!(table.position().0, table.flippers()[1].pivot.0);
}

#[test]
fn a_single_ball_can_promote_and_start_an_ensign_mission() {
    let mut table = complete_practice();
    for (multiplier, cells) in [(2, 12), (3, 0)] {
        transfer_to_left(&mut table, GateTarget::Multiplier);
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
    transfer_to_left(&mut table, GateTarget::Multiplier);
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

fn start_science(mut table: Table) -> Table {
    transfer_to_left(&mut table, GateTarget::Mission);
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

    table
}

fn assert_bank_dropped(table: &Table, bank: TargetBank) {
    let down = [Spot::Top, Spot::Middle, Spot::Bottom]
        .map(|spot| table.status().target_down(Target { bank, spot }));
    assert_eq!(down, [true; 3], "{bank:?}");
}

#[test]
fn the_guided_science_route_works_with_the_right_kickback_spent() {
    let mut table = complete_practice();
    // A short backhand falls outside the sling. Catch the kickback
    // on the opposite side, then transfer back through the fuel chute.
    table.set_flipper(Right, false);
    ticks(&mut table, 39);
    table.set_flipper(Right, true);
    ticks(&mut table, 215);
    table.set_flipper(Left, true);
    ticks(&mut table, 290);
    assert!(!table.status().lane_lit(TableEvent::Lane(Lane::Out(Right))));
    assert_eq!(table.position().0, table.flippers()[0].pivot.0);
    hyper_to_fuel_and_bonus(&mut table);
    let mut table = start_science(table);
    assert!(table.status().guides_shot(Shot::Orbit));
    assert_eq!(
        table.status().suggested_gate(),
        Some(GateTarget::Multiplier)
    );
    transfer_to_left(&mut table, GateTarget::Multiplier);
    assert_bank_dropped(&table, TargetBank::Multiplier);
    science_targets(&table, 6);
    hyper_to_fuel_and_bonus(&mut table);
    assert!(table.status().guides_shot(Shot::LaunchRamp));
    assert_eq!(table.status().suggested_gate(), Some(GateTarget::Mission));
    transfer_to_left(&mut table, GateTarget::Mission);
    assert_bank_dropped(&table, TargetBank::Medal);
    science_targets(&table, 3);
    hyper_to_fuel_and_bonus(&mut table);
    assert!(table.status().guides_shot(Shot::Orbit));
    assert_eq!(table.status().suggested_gate(), None);
    shoot(&mut table, Right, Shot::Orbit);
    ticks(&mut table, 520);
    science_complete(&table);
}

#[test]
fn a_player_can_choose_the_boosters_first_and_finish_on_the_medals() {
    let mut table = start_science(complete_practice());
    shoot(&mut table, Right, Shot::Orbit);
    ticks(&mut table, 520);
    assert_bank_dropped(&table, TargetBank::Booster);
    science_targets(&table, 6);
    transfer_to_left(&mut table, GateTarget::Multiplier);
    assert_bank_dropped(&table, TargetBank::Multiplier);
    science_targets(&table, 3);
    hyper_to_fuel_and_bonus(&mut table);
    transfer_to_left(&mut table, GateTarget::Mission);
    science_complete(&table);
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
