use pinball_core::{
    GateTarget, Lane, Mission, MissionStatus, RAMP_GATE, Shot,
    Side::{Left, Right},
    Spot, Table, TableEvent, TargetBank,
};

fn advance(table: &mut Table, ticks: usize) {
    for _ in 0..ticks {
        table.tick();
    }
    assert!(table.is_live());
}

fn flip_from_catch(roll: usize) -> Table {
    let mut table = Table::default();
    table.launch(0.);
    table.set_flipper(Right, true);
    advance(&mut table, 440);
    table.set_flipper(Right, false);
    advance(&mut table, roll);
    table.set_flipper(Right, true);
    table
}

fn ride(roll: usize) -> Table {
    let mut table = flip_from_catch(roll);
    advance(&mut table, 54);
    assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
    assert!(!table.upcoming_gate().unwrap().open);
    table
}

#[test]
fn shots_either_side_of_blue_reach_the_medal_bank_without_a_ramp_ride() {
    for (roll, expected) in [(38, Spot::Middle), (50, Spot::Bottom)] {
        let mut table = flip_from_catch(roll);
        let hit = (0..40).find_map(|_| {
            let event = table.tick();
            assert!(table.active_shot().is_none());
            assert!(table.upcoming_gate().is_none());
            event
        });
        let Some(TableEvent::Target(target)) = hit else {
            panic!("Expected a switch above the ramp, got {hit:?}");
        };
        assert_eq!(target.bank, TargetBank::Medal);
        assert_eq!(target.spot, expected);
    }
}

#[test]
fn blue_on_the_left_arm_can_also_make_the_ramp() {
    let mut caught = ride(44);
    divert(&mut caught, GateTarget::RightHazard);
    bank_and_catch(&mut caught, TargetBank::RightHazard);
    caught.set_flipper(Left, false);
    caught.set_flipper(Right, false);
    for roll in [44, 46, 48] {
        let mut table = caught;
        advance(&mut table, roll);
        table.set_flipper(Left, true);
        advance(&mut table, 28);
        assert_eq!(table.active_shot(), Some(Shot::LaunchRamp), "roll {roll}");
    }
}

#[test]
fn the_raised_return_passes_outside_the_shooter_then_feeds_the_right_arm() {
    let mut table = ride(44);
    assert!((0..100).any(|_| {
        table.tick();
        table.position().0 > pinball_core::LAUNCH_RAIL[0].0 + pinball_core::RADIUS
    }));
    assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
    advance(&mut table, 300);
    assert!((table.position().0 - 216.).abs() < 1.);
}

fn divert(table: &mut Table, target: GateTarget) {
    table.set_flipper(Left, true);
    advance(table, 12);
    if target == GateTarget::Mission {
        table.set_flipper(Right, false);
        advance(table, 8);
    }
    let gate = table.upcoming_gate().unwrap();
    assert!(gate.open);
    assert_eq!(gate.target, target);
    let before = table.status().score;
    assert!((0..90).any(|_| {
        table.tick();
        table.active_shot().is_none()
    }));
    assert_eq!(table.status().score, before);
    let (x, y) = table.position();
    assert!((x - RAMP_GATE.0).hypot(y - RAMP_GATE.1) < 4.);
}

fn bank_and_catch(table: &mut Table, bank: TargetBank) -> Vec<Spot> {
    let mut hits = Vec::new();
    for _ in 0..540 {
        if let Some(TableEvent::Target(target)) = table.tick()
            && target.bank == bank
        {
            hits.push(target.spot);
        }
    }
    assert!(table.is_live() && (table.position().0 - 81.).abs() < 1.);
    hits
}

fn aimed_returns(target: GateTarget) -> [Table; 3] {
    [42, 44, 46].map(|roll| {
        let mut table = ride(roll);
        divert(&mut table, target);
        table
    })
}

#[test]
fn both_hands_send_the_ramp_through_real_hazards_and_the_bonus_lane() {
    for mut table in aimed_returns(GateTarget::RightHazard) {
        assert_eq!(
            bank_and_catch(&mut table, TargetBank::RightHazard),
            [Spot::Bottom, Spot::Middle, Spot::Top]
        );
        assert!(
            table
                .status()
                .lane_lit(TableEvent::Lane(Lane::Launch(Spot::Top)))
        );
        assert!(table.status().fuel_seconds >= 30);
    }
}

#[test]
fn lifting_right_before_the_gate_selects_science_and_catches_on_left() {
    for mut table in aimed_returns(GateTarget::Mission) {
        assert_eq!(table.status().mission, MissionStatus::Choose);
        let hits = bank_and_catch(&mut table, TargetBank::Mission);
        for slot in [Spot::Top, Spot::Middle, Spot::Bottom] {
            assert!(hits.contains(&slot), "{hits:?}");
        }
        assert!(
            table
                .status()
                .lane_lit(TableEvent::Lane(Lane::Launch(Spot::Middle)))
        );
        assert_eq!(
            table.status().mission,
            MissionStatus::Ready(Mission::Science)
        );
    }
}

#[test]
fn lifting_left_closes_the_gate_and_keeps_the_original_right_return() {
    let mut table = ride(44);
    table.set_flipper(Left, true);
    advance(&mut table, 12);
    assert!(table.upcoming_gate().unwrap().open);
    table.set_flipper(Left, false);
    advance(&mut table, 12);
    assert!(!table.upcoming_gate().unwrap().open);
    advance(&mut table, 260);
    assert!((table.position().0 - 216.).abs() < 1.);
    assert_eq!(table.status().mission, MissionStatus::Choose);
}
