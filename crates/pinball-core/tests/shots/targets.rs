use super::{advance, enter, from_catch};
use pinball_core::{
    FuelRollover, GateTarget, Lane, SHOT_PATHS, Shot,
    Side::{self, Left, Right},
    Spot::{Bottom, Middle, Top},
    TICKS_PER_SECOND, Table, TableEvent as Hit, Target, TargetBank,
};

#[test]
fn a_single_flip_off_either_arm_fills_at_the_crest_before_any_return() {
    let ramp = SHOT_PATHS
        .iter()
        .find(|p| p.shot == Shot::LaunchRamp)
        .unwrap();
    let (index, height) = ramp.crest();
    let (x, y) = ramp.point(index);
    for side in [Left, Right] {
        let mut caught = Table::default();
        caught.set_flipper(side, true);
        caught.launch(1.);
        for seconds in [3, 0] {
            let delay = (caught.status().fuel_seconds - seconds) * TICKS_PER_SECOND;
            advance(&mut caught, delay as usize);
            for roll in 54..=58 {
                let mut t = caught;
                t.set_flipper(side, false);
                advance(&mut t, roll);
                t.set_flipper(side, true);
                enter(&mut t, Shot::LaunchRamp);
                let before = t.status();
                assert!(before.fuel_seconds <= seconds);
                for _ in 0..120 {
                    if let Some(e) = t.tick() {
                        assert_eq!(e, Hit::Shot(Shot::LaunchRamp));
                        break;
                    }
                    assert!(t.status().fuel_seconds <= seconds);
                }
                let (bx, by) = t.position();
                assert!((bx - x).hypot(by - y) < 5.);
                assert!((t.elevation() - height).abs() < 0.5);
                assert_eq!(t.status().fuel_seconds, 33, "{side:?} at {roll}");
                assert_eq!(t.status().score - before.score, 10_000);
                assert!(matches!(
                    t.status().mission,
                    pinball_core::MissionStatus::Active { .. }
                ));
                advance(&mut t, TICKS_PER_SECOND as usize);
                assert_eq!(t.status().fuel_seconds, 32);
            }
        }
    }
}

#[test]
fn every_exit_uses_the_same_spinner_before_the_gate() {
    for (left, right, exit) in [
        (false, true, None),
        (false, false, Some(GateTarget::LeftReturn)),
        (true, false, Some(GateTarget::Mission)),
        (true, true, Some(GateTarget::RightHazard)),
    ] {
        let mut t = from_catch(Right, 56);
        enter(&mut t, Shot::LaunchRamp);
        t.set_flipper(Left, left);
        t.set_flipper(Right, right);
        let before = t.status();
        assert!(before.fuel_seconds < 33);
        let contact = (0..120).find_map(|_| t.tick());
        assert_eq!(contact, Some(Hit::Shot(Shot::LaunchRamp)));
        assert_eq!(t.status().fuel_seconds, 33);
        let gate = t.upcoming_gate().unwrap();
        assert_eq!(gate.open.then_some(gate.target), exit);
        let score = t.status().score;
        assert!((0..180).any(|_| {
            assert_eq!(t.tick(), None);
            assert_eq!(t.status().score, score);
            t.active_shot().is_none()
        }));
    }
}

fn tap_tip(arm: Side, roll: usize, expected: GateTarget) -> Vec<Hit> {
    let mut t = from_catch(arm, roll);
    advance(&mut t, 12);
    t.set_flipper(arm, false);
    enter(&mut t, expected.shot());
    let gate = t.upcoming_gate().unwrap();
    assert!(gate.open && gate.target == expected);
    let mut contacts = vec![];
    for _ in 0..600 {
        if let Some(hit) = t.tick() {
            contacts.push(hit);
        }
        if t.active_shot().is_none() {
            t.set_flipper(arm, true);
        }
    }
    assert!(t.is_live());
    assert!((t.position().0 - t.flippers()[arm as usize].pivot.0).abs() < 6.);
    let caught = t.position();
    advance(&mut t, 12);
    assert_eq!(t.position(), caught);
    contacts
}

#[test]
fn tapping_the_tip_opens_two_repeatable_bank_shots_and_returns_to_the_same_arm() {
    for roll in 70..=75 {
        let orbit = tap_tip(Right, roll, GateTarget::UpperLanes);
        let hyper = tap_tip(Left, roll, GateTarget::LeftHazard);
        assert_eq!(orbit[0], Hit::Shot(Shot::Orbit));
        assert_eq!(hyper[0], Hit::Shot(Shot::Hyperspace));
        for spot in [Top, Middle, Bottom] {
            let plate = |bank| Hit::Target(Target { bank, spot });
            assert!(orbit.contains(&plate(TargetBank::Fuel)));
            assert!(hyper.contains(&plate(TargetBank::LeftHazard)));
        }
        for lane in [Middle, Bottom] {
            assert!(orbit.contains(&Hit::Reentry(lane)));
        }
        assert!(hyper.contains(&Hit::Refuel(FuelRollover::TwoThirds)));
    }
}

fn first_shot(arm: Side, roll: usize) -> Hit {
    let mut t = from_catch(arm, roll);
    let mut previous = t.position().1;
    for tick in 0..150 {
        let contact = t.tick();
        let y = t.position().1;
        assert!(
            tick < 6 || y <= previous,
            "a bank or falling return intervened"
        );
        if let Some(event) = contact
            && !matches!(event, Hit::Spinner(_))
        {
            return event;
        }
        previous = y;
    }
    panic!("No contact from {arm:?} at {roll}");
}

#[test]
fn both_flippers_have_unobstructed_lines_to_the_launch_switches_and_space_warp() {
    for (spot, left, right) in [
        (Top, 59..=59, 50..=51),
        (Middle, 60..=61, 46..=48),
        (Bottom, 62..=63, 41..=44),
    ] {
        for (side, window) in [(Left, left), (Right, right)] {
            for roll in window {
                assert_eq!(first_shot(side, roll), Hit::Lane(Lane::Launch(spot)));
            }
        }
    }
    for (arm, window) in [(Left, 45..=49), (Right, 60..=62)] {
        for roll in window {
            assert_eq!(first_shot(arm, roll), Hit::SpaceWarp);
        }
    }
}

#[test]
fn the_fuel_strip_registers_each_pass_including_between_the_lamps() {
    use FuelRollover::{Half, OneSixth, OneThird};
    // The outer timings at 42 and 67 pass within a unit of an edge.
    for (level, left, right) in [
        (Half, 35..=36, 67..=69),
        (OneThird, 37..=39, 66..=66),
        (OneSixth, 40..=42, 64..=65),
    ] {
        for (side, window) in [(Left, left), (Right, right)] {
            for roll in window {
                assert_eq!(first_shot(side, roll), Hit::Refuel(level));
            }
        }
    }
    // A shot toward pocket 3 crosses the same switch on the return.
    // Let the clock run low enough to see the first top-up.
    let mut t = Table::default();
    t.launch(0.2 / 0.85);
    t.set_flipper(Left, true);
    advance(&mut t, 28 * TICKS_PER_SECOND as usize);
    t.set_flipper(Left, false);
    advance(&mut t, 35);
    t.set_flipper(Left, true);
    let mut crossings = Vec::new();
    for _ in 0..2 * TICKS_PER_SECOND {
        let (y, score) = (t.position().1, t.status().score);
        if let Some(Hit::Refuel(level)) = t.tick() {
            assert_eq!(t.status().score - score, 500);
            assert_eq!(t.status().fuel_seconds, 17);
            crossings.push((level, t.position().1 < y));
        }
    }
    assert_eq!(crossings, [(Half, true), (Half, false)]);
}

#[test]
fn the_black_hole_has_a_line_from_each_arm_and_a_catchable_exit() {
    for (arm, roll) in [(Left, 41), (Left, 42), (Right, 62)] {
        let mut t = from_catch(arm, roll);
        let first = (0..120)
            .filter_map(|_| t.tick())
            .find(|e| !matches!(e, Hit::Spinner(_) | Hit::SpaceWarp | Hit::Refuel(_)));
        assert_eq!(first, Some(Hit::Shot(Shot::BlackHole)));
        t.set_flipper(Left, true);
        advance(&mut t, 480);
        assert!((t.position().0 - t.flippers()[0].pivot.0).abs() < 6.);
    }
}

#[test]
fn the_far_corner_and_boosters_are_direct_shots_with_catchable_returns() {
    use TargetBank::{Booster, RightHazard};
    for (arm, roll, bank, spot, catch) in [
        (Left, 64, RightHazard, Top, Right),
        (Left, 65, RightHazard, Middle, Right),
        (Left, 66, RightHazard, Bottom, Left),
        (Right, 38, RightHazard, Bottom, Left),
        (Right, 39, RightHazard, Bottom, Left),
        (Left, 67, Booster, Top, Right),
        (Left, 68, Booster, Middle, Right),
        (Left, 69, Booster, Bottom, Left),
        (Right, 35, Booster, Bottom, Right),
        (Right, 36, Booster, Middle, Right),
        (Right, 37, Booster, Top, Right),
    ] {
        let hit = Hit::Target(Target { bank, spot });
        assert_eq!(first_shot(arm, roll), hit, "{arm:?} at {roll}");
        let mut t = from_catch(arm, roll);
        t.set_flipper(catch, true);
        for _ in 0..6 * TICKS_PER_SECOND {
            assert!(
                !matches!(t.tick(), Some(Hit::Lane(Lane::Out(_)))),
                "{arm:?} at {roll} needed a kickback"
            );
            assert!(!t.recovering());
        }
        let pivot = t.flippers()[catch as usize].pivot;
        assert!(
            (t.position().0 - pivot.0).abs() < 6.,
            "{arm:?} at {roll} missed {catch:?}"
        );
    }
}
