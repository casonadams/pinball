use pinball_core::{
    GateTarget, Lane, Mission, MissionStatus, RAMP_GATE, Shot,
    Side::{Left, Right},
    Spot, Table, TableEvent, Target, TargetBank,
};

use super::{advance, from_catch};

fn ride(roll: usize) -> Table {
    let mut table = from_catch(Right, roll);
    advance(&mut table, 54);
    assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
    assert!(!table.upcoming_gate().unwrap().open);
    table
}

fn targets_on_the_bed(roll: usize) -> Vec<Target> {
    let mut table = from_catch(Right, roll);
    let mut hits = Vec::new();
    for _ in 0..54 {
        let event = table.tick();
        assert!(table.active_shot().is_none());
        assert!(table.upcoming_gate().is_none());
        if let Some(TableEvent::Target(target)) = event {
            hits.push(target);
        }
    }
    hits
}

#[test]
fn shots_either_side_of_blue_reach_the_medal_bank_without_a_ramp_ride() {
    let medal = |spot| Target {
        bank: TargetBank::Medal,
        spot,
    };
    let destination = Target {
        bank: TargetBank::Destination,
        spot: Spot::Bottom,
    };
    assert_eq!(targets_on_the_bed(60), [medal(Spot::Bottom)]);
    assert_eq!(targets_on_the_bed(68), [destination, medal(Spot::Top)]);
}

#[test]
fn blue_on_the_left_arm_can_also_make_the_ramp() {
    let mut caught = ride(64);
    divert(&mut caught, GateTarget::RightHazard);
    bank_and_catch(&mut caught, TargetBank::RightHazard);
    caught.set_flipper(Left, false);
    caught.set_flipper(Right, false);
    for roll in [62, 64, 67] {
        let mut table = caught;
        advance(&mut table, roll);
        table.set_flipper(Left, true);
        advance(&mut table, 28);
        assert_eq!(table.active_shot(), Some(Shot::LaunchRamp), "roll {roll}");
    }
}

#[test]
fn the_same_timing_on_either_arm_drives_an_equal_climb() {
    for roll in 62..=67 {
        let mut left = from_catch(Left, roll);
        let mut right = from_catch(Right, roll);
        let mut reached = false;
        for _ in 0..100 {
            let hit = left.tick();
            assert_eq!(hit, right.tick(), "switch at roll {roll}");
            assert!(
                (left.elevation() - right.elevation()).abs() < 0.1,
                "roll {roll}"
            );
            if hit == Some(TableEvent::Shot(Shot::LaunchRamp)) {
                reached = true;
                break;
            }
        }
        assert!(reached, "missed crest at roll {roll}");
    }
}

#[test]
fn releasing_an_angled_shot_sends_the_ball_through_the_left_inlane() {
    for roll in 63..=67 {
        let mut table = ride(roll);
        table.set_flipper(Right, false);
        advance(&mut table, 12);
        let gate = table.upcoming_gate().unwrap();
        assert!(gate.open);
        assert_eq!(gate.target, GateTarget::LeftReturn);
        assert!((0..60).any(|_| {
            table.tick();
            table.active_shot().is_none()
        }));
        let (x, y) = table.position();
        assert!((x - RAMP_GATE.0).hypot(y - RAMP_GATE.1) < 4.);
        table.set_flipper(Left, true);
        let events: Vec<_> = (0..355).filter_map(|_| table.tick()).collect();
        assert_eq!(events, [TableEvent::Lane(Lane::Return(Left))]);
        assert_eq!(table.position().0, table.flippers()[0].pivot.0);
        let held = table.position();
        advance(&mut table, 24);
        assert_eq!(table.position(), held);
    }
}

#[test]
fn a_straighter_approach_or_a_right_hold_keeps_the_outer_return() {
    for (arm, roll, hold) in [(Left, 64, false), (Right, 62, false), (Right, 64, true)] {
        let mut table = from_catch(arm, roll);
        assert!((0..40).any(|_| {
            table.tick();
            table.active_shot() == Some(Shot::LaunchRamp)
        }));
        table.set_flipper(arm, false);
        advance(&mut table, 16);
        if hold {
            assert!(table.upcoming_gate().unwrap().open);
            table.set_flipper(Right, true);
            advance(&mut table, 12);
        }
        assert!(!table.upcoming_gate().unwrap().open);
        let events: Vec<_> = (0..300)
            .filter_map(|_| {
                let event = table.tick();
                if table.active_shot().is_none() {
                    table.set_flipper(Right, true);
                }
                event
            })
            .collect();
        assert_eq!(
            events,
            [
                TableEvent::Shot(Shot::LaunchRamp),
                TableEvent::Lane(Lane::Return(Right))
            ]
        );
        advance(&mut table, 120);
        assert_eq!(table.position().0, table.flippers()[1].pivot.0);
    }
}

#[test]
fn the_raised_return_passes_outside_the_shooter_then_feeds_the_right_arm() {
    let mut table = ride(64);
    assert!((0..100).any(|_| {
        table.tick();
        table.position().0 > pinball_core::WIDTH + pinball_core::RADIUS
    }));
    assert_eq!(table.active_shot(), Some(Shot::LaunchRamp));
    advance(&mut table, 300);
    assert_eq!(table.position().0, table.flippers()[1].pivot.0);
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
    assert!((0..90).any(|_| {
        let score = table.status().score;
        let event = table.tick();
        if table.active_shot().is_some() {
            return false;
        }
        assert_eq!(event, None);
        assert_eq!(table.status().score, score);
        true
    }));
    let (x, y) = table.position();
    assert!((x - RAMP_GATE.0).hypot(y - RAMP_GATE.1) < 4.);
}

fn bank_and_catch(table: &mut Table, bank: TargetBank) -> Vec<Spot> {
    let mut hits = Vec::new();
    for _ in 0..595 {
        if let Some(TableEvent::Target(target)) = table.tick()
            && target.bank == bank
        {
            hits.push(target.spot);
        }
    }
    assert!(table.is_live());
    assert_eq!(table.position().0, table.flippers()[0].pivot.0);
    hits
}

fn aimed_returns(target: GateTarget) -> [Table; 3] {
    [62, 64, 67].map(|roll| {
        let mut table = ride(roll);
        divert(&mut table, target);
        table
    })
}

#[test]
fn the_gate_choice_holds_while_the_ball_drops_into_the_kicker() {
    let mut table = ride(64);
    table.set_flipper(Left, true);
    assert!((0..100).any(|_| {
        table.tick();
        table.position() == RAMP_GATE && table.elevation() < 25.
    }));
    let start = table.elevation();
    assert!(start > 20.);
    let score = table.status().score;
    table.set_flipper(Right, false);
    let mut levels = 0;
    for _ in 0..12 {
        let before = table.elevation();
        assert_eq!(table.tick(), None);
        assert!(table.elevation() < before);
        assert_eq!(table.status().score, score);
        if table.active_shot().is_none() {
            break;
        }
        assert_eq!(table.position(), RAMP_GATE);
        levels += 1;
    }
    assert!(levels >= 4);
    assert_eq!(table.elevation(), 0.);
    assert_eq!(
        bank_and_catch(&mut table, TargetBank::RightHazard),
        [Spot::Bottom, Spot::Middle, Spot::Top]
    );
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
        assert!(table.status().fuel_seconds > 22);
        assert_eq!(
            table.status().mission,
            MissionStatus::Ready(Mission::Science)
        );
    }
}

#[test]
fn lifting_left_closes_the_gate_and_keeps_the_original_right_return() {
    let mut table = ride(64);
    table.set_flipper(Left, true);
    advance(&mut table, 12);
    assert!(table.upcoming_gate().unwrap().open);
    table.set_flipper(Left, false);
    advance(&mut table, 12);
    assert!(!table.upcoming_gate().unwrap().open);
    advance(&mut table, 330);
    assert_eq!(table.position().0, table.flippers()[1].pivot.0);
    assert_eq!(table.status().mission, MissionStatus::Choose);
}
