#[path = "shots/ramp.rs"]
mod ramp;

use pinball_core::{FIXTURES, FixtureKind, Nudge, SHOT_PATHS, Shot, Side, Table};

#[test]
fn sideways_deflection_past_hyperspace_can_reach_the_boosters() {
    use pinball_core::{TableEvent, TargetBank};
    let path = SHOT_PATHS
        .iter()
        .find(|p| p.shot == Shot::Hyperspace)
        .unwrap();
    let mut table = launch(0.020 / 0.85, Some((222, Side::Right)));
    let mut passed = false;
    for _ in 0..42 {
        let hit = table.tick();
        assert_ne!(table.active_shot(), Some(Shot::Hyperspace));
        let (x, y) = table.position();
        passed |= (path.mouth.0 - x).hypot(path.mouth.1 - y) < path.radius;
        if let Some(TableEvent::Target(target)) = hit {
            assert!(passed);
            assert_eq!(target.bank, TargetBank::Booster);
            return;
        }
    }
    panic!("Missed the booster bank");
}

#[test]
fn playable_shots_capture_once_and_release_to_their_exit() {
    for (shot, charge, flipper, points) in [
        (
            Shot::LaunchRamp,
            0.754 / 0.85,
            Some((136, Side::Left)),
            5_000,
        ),
        (
            Shot::Hyperspace,
            0.307 / 0.85,
            Some((251, Side::Right)),
            35_000,
        ),
        (Shot::BlackHole, 0.508 / 0.85, None, 20_000),
        (Shot::YellowWormhole, 0.0, Some((214, Side::Right)), 2_500),
        (Shot::RedWormhole, 0.818 / 0.85, None, 2_500),
        (Shot::GreenWormhole, 0.0, Some((218, Side::Right)), 2_500),
        (Shot::Orbit, 0.0, Some((216, Side::Right)), 15_000),
    ] {
        let (mut table, awarded) = enter(shot, charge, flipper);
        assert_eq!(awarded, points, "{shot:?} entry award");
        if shot == Shot::Hyperspace {
            assert!(table.status().skill_shot.is_some());
            table.set_flipper(Side::Right, false);
        }
        let score = table.status().score;
        let path = SHOT_PATHS.iter().find(|path| path.shot == shot).unwrap();
        for _ in 0..200 {
            if table.active_shot().is_none() {
                break;
            }
            assert_eq!(table.active_shot(), Some(shot));
            assert_eq!(
                table.status().score,
                score,
                "{shot:?} scored while in transit"
            );
            table.tick();
        }
        assert!(table.is_live());
        assert_eq!(table.active_shot(), None);
        let (x, y) = table.position();
        assert!(
            (x - path.exit.0).hypot(y - path.exit.1) < 3.0,
            "{shot:?} released at {:?}",
            (x, y)
        );
        for _ in 0..8 {
            table.tick();
            assert_eq!(table.active_shot(), None, "{shot:?} immediately recaptured");
        }
    }
}

#[test]
fn an_unmatched_wormhole_shot_uses_the_lit_pockets_exit() {
    let mut table = launch(0.0, Some((212, Side::Right)));
    let mut awarded = None;
    for _ in 0..400 {
        let before = table.status();
        table.tick();
        if table.active_shot() == Some(Shot::YellowWormhole) {
            assert_eq!(before.wormhole_destination, Some(Shot::GreenWormhole));
            awarded = Some(table.status().score - before.score);
            break;
        }
    }
    assert_eq!(awarded, Some(7_500));
    assert_eq!(table.status().wormhole_destination, None);
    assert!(!table.status().replay);
    let score = table.status().score;
    for _ in 0..60 {
        if table.active_shot().is_none() {
            break;
        }
        table.tick();
        assert_eq!(table.status().score, score);
    }
    let exit = SHOT_PATHS
        .iter()
        .find(|path| path.shot == Shot::GreenWormhole)
        .unwrap()
        .exit;
    let (x, y) = table.position();
    assert!(table.is_live() && table.active_shot().is_none());
    assert!((x - exit.0).hypot(y - exit.1) < 3.0);
}

#[test]
fn raised_ramp_crosses_a_bumper_without_contact_or_nudge() {
    let (mut table, _) = enter(Shot::LaunchRamp, 0.754 / 0.85, Some((136, Side::Left)));
    let path = SHOT_PATHS
        .iter()
        .find(|path| path.shot == Shot::LaunchRamp)
        .unwrap();
    let bumper = FIXTURES
        .iter()
        .find(|fixture| {
            matches!(fixture.kind, FixtureKind::Bumper) && path.deck.contains(&fixture.start)
        })
        .unwrap();
    let mut nudged = table;
    let mut crossed = false;
    for _ in 0..150 {
        if table.active_shot().is_none() {
            break;
        }
        let (x, y) = table.position();
        crossed |= (x - bumper.start.0).hypot(y - bumper.start.1) < bumper.radius;
        nudged.nudge(Nudge::Left);
        table.tick();
        nudged.tick();
        assert_eq!(table.position(), nudged.position());
    }
    assert!(crossed);
}

fn launch(charge: f32, flip: Option<(usize, Side)>) -> Table {
    let mut table = Table::default();
    table.launch(charge);
    if let Some((delay, side)) = flip {
        for _ in 0..delay {
            table.tick();
        }
        assert!(table.is_live() && table.position().1 > 380.0);
        table.set_flipper(side, true);
    }
    table
}

fn enter(shot: Shot, charge: f32, flip: Option<(usize, Side)>) -> (Table, u64) {
    let mut table = launch(charge, flip);
    for _ in 0..400 {
        let before = table.status().score;
        table.tick();
        if table.active_shot() == Some(shot) {
            return (table, table.status().score - before);
        }
    }
    panic!("{shot:?} was not reached");
}

#[test]
fn all_six_fuel_switches_are_reachable_and_score_at_the_drawn_strip() {
    use pinball_core::{FuelRollover::*, SENSORS, TableEvent};

    for (level, ms) in [
        (Full, 739),
        (FiveSixths, 797),
        (TwoThirds, 545),
        (Half, 499),
        (OneThird, 684),
        (OneSixth, 700),
    ] {
        let switch = SENSORS
            .iter()
            .find(|s| s.event == TableEvent::Refuel(level))
            .unwrap();
        let (cx, cy) = switch.center;
        let mut table = launch(ms as f32 / 1000.0 / 0.85, None);
        let scored = (0..700).any(|_| {
            let before = table.status().score;
            let previous_y = table.position().1;
            table.tick();
            let (x, y) = table.position();
            previous_y < cy
                && y >= cy
                && (x - cx).abs() <= switch.half_width
                && table.is_live()
                && table.active_shot().is_none()
                && table.status().score == before + 500
        });
        assert!(scored, "did not score at {level:?}");
    }
}

#[test]
fn ramp_reflex_lights_on_exit_and_pays_on_a_quick_return() {
    let (mut table, _) = enter(Shot::LaunchRamp, 0.754 / 0.85, Some((136, Side::Left)));
    for _ in 0..150 {
        if table.active_shot().is_none() {
            break;
        }
        assert!(!table.status().ramp_reflex_lit);
        table.tick();
    }
    assert!(table.status().ramp_reflex_lit);

    let mut table = launch(0.0, Some((206, Side::Right)));
    for _ in 0..500 {
        let before = table.status();
        table.tick();
        if table.active_shot() == Some(Shot::LaunchRamp) {
            assert!(before.ramp_reflex_lit);
            assert_eq!(table.status().score - before.score, 25_000);
            return;
        }
    }
    panic!("missed the lit ramp");
}

fn orbit_exit(divert: bool) -> Table {
    let (mut table, _) = enter(Shot::Orbit, 0., Some((216, Side::Right)));
    table.set_flipper(Side::Left, divert);
    assert!((0..120).any(|_| {
        table.tick();
        table.active_shot().is_none()
    }));
    let (x, y) = table.position();
    let gate = if divert {
        pinball_core::ORBIT_GATE
    } else {
        (134., 40.)
    };
    assert!((x - gate.0).hypot(y - gate.1) < 3.);
    assert_eq!(table.status().multiplier, 1);
    assert!(table.upcoming_gate().is_none());
    for _ in 0..110 {
        table.tick();
    }
    table
}

fn check_orbit_catch(mut table: Table, multiplier: u64, x: f32) {
    for _ in 0..410 {
        table.tick();
    }
    assert_eq!(table.status().multiplier, multiplier);
    assert!(table.is_live() && (table.position().0 - x).abs() < 1.);
}

#[test]
fn default_orbit_earns_a_lane_and_returns_to_the_right() {
    use pinball_core::{Spot, TableEvent};
    let table = orbit_exit(false);
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    check_orbit_catch(table, 1, 216.);
}

#[test]
fn holding_left_at_the_orbit_gate_drops_into_the_multiplier_bank() {
    use pinball_core::{Spot, Target, TargetBank};
    let table = orbit_exit(true);
    assert!(table.target_lit(Target {
        bank: TargetBank::Multiplier,
        spot: Spot::Middle
    }));
    assert_eq!(table.status().multiplier_targets, 2);
    check_orbit_catch(table, 2, 81.);
}
