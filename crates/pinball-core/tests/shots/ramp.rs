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

fn ride(roll: usize) -> Table {
    let mut table = Table::default();
    table.launch(0.);
    table.set_flipper(Right, true);
    advance(&mut table, 440);
    table.set_flipper(Right, false);
    advance(&mut table, roll);
    table.set_flipper(Right, true);
    advance(&mut table, 54);
    assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
    assert!(!table.upcoming_gate().unwrap().open);
    table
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

#[test]
fn both_hands_send_the_ramp_through_real_hazards_and_the_bonus_lane() {
    for roll in [38, 44, 50] {
        let mut table = ride(roll);
        divert(&mut table, GateTarget::RightHazard);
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
    for roll in [38, 44, 50] {
        let mut table = ride(roll);
        divert(&mut table, GateTarget::Mission);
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
