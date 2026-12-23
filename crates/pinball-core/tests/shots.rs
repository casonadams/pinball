#[path = "shots/approaches.rs"]
mod approaches;
#[path = "shots/ramp.rs"]
mod ramp;
#[path = "shots/targets.rs"]
mod targets;

use pinball_core::{FIXTURES, FixtureKind, Nudge, SHOT_PATHS, Shot, Side, Table, TableEvent};

fn advance(table: &mut Table, ticks: usize) {
    for _ in 0..ticks {
        table.tick();
    }
    assert!(table.is_live());
}

fn from_catch(side: Side, roll: usize) -> Table {
    let mut table = Table::default();
    table.launch(if side == Side::Left { 0.200 / 0.85 } else { 0. });
    table.set_flipper(side, true);
    // Let the five-second skill reflex expire before the test shot.
    advance(&mut table, 840);
    let held = table.position();
    advance(&mut table, 12);
    assert_eq!(table.position(), held);
    table.set_flipper(side, false);
    advance(&mut table, roll);
    table.set_flipper(side, true);
    table
}

#[test]
fn sideways_deflection_past_hyperspace_can_reach_the_boosters() {
    use pinball_core::TargetBank;
    let path = SHOT_PATHS
        .iter()
        .find(|p| p.shot == Shot::Hyperspace)
        .unwrap();
    let mut table = launch(0.170 / 0.85, (351, Side::Left));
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
    for (shot, ms, delay, side, points) in [
        (Shot::LaunchRamp, 425, 324, Side::Right, 5_000),
        (Shot::Hyperspace, 423, 552, Side::Left, 10_000),
        (Shot::BlackHole, 0, 241, Side::Right, 20_000),
        (Shot::YellowWormhole, 0, 240, Side::Right, 2_500),
        (Shot::RedWormhole, 444, 371, Side::Right, 2_500),
        (Shot::GreenWormhole, 6, 238, Side::Right, 2_500),
        (Shot::Orbit, 0, 238, Side::Right, 15_000),
    ] {
        let table = launch(ms as f32 / 1000. / 0.85, (delay, side));
        let (mut table, awarded) = earn(table, shot);
        assert_eq!(awarded, points, "{shot:?} award");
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
    let mut table = launch(0.460 / 0.85, (535, Side::Right));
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
    assert_eq!(table.pocket_exit(), Some(Shot::GreenWormhole));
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
    assert_eq!(table.pocket_exit(), None);
    assert!((x - exit.0).hypot(y - exit.1) < 3.0);
}

#[test]
fn raised_ramp_crosses_a_bumper_without_contact_or_nudge() {
    let mut table = from_catch(Side::Right, 64);
    enter(&mut table, Shot::LaunchRamp);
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

fn launch(charge: f32, (delay, side): (usize, Side)) -> Table {
    let mut table = Table::default();
    table.launch(charge);
    for _ in 0..delay {
        table.tick();
    }
    assert!(table.is_live() && table.position().1 > 480.0);
    table.set_flipper(side, true);
    table
}

fn enter(table: &mut Table, shot: Shot) {
    assert!(
        (0..85).any(|_| {
            table.tick();
            table.active_shot() == Some(shot)
        }),
        "{shot:?} was not reached"
    );
}

fn earn(mut table: Table, shot: Shot) -> (Table, u64) {
    for _ in 0..160 {
        let before = table.status().score;
        if table.tick() == Some(TableEvent::Shot(shot)) {
            assert_eq!(table.active_shot(), Some(shot));
            return (table, table.status().score - before);
        }
    }
    panic!("{shot:?} was not earned");
}

#[test]
fn all_six_fuel_switches_are_reachable_and_score_at_the_drawn_strip() {
    use pinball_core::{FuelRollover::*, SENSORS};

    for (level, ms, flip) in [
        (Full, 6, 236),
        (FiveSixths, 6, 246),
        (TwoThirds, 0, 228),
        (Half, 3, 244),
        (OneThird, 2, 235),
        (OneSixth, 3, 231),
    ] {
        let switch = SENSORS
            .iter()
            .find(|s| s.event == TableEvent::Refuel(level))
            .unwrap();
        let (cx, cy) = switch.center;
        let mut table = launch(ms as f32 / 1000.0 / 0.85, (flip, Side::Right));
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
    let mut table = from_catch(Side::Right, 64);
    enter(&mut table, Shot::LaunchRamp);
    for _ in 0..200 {
        if table.active_shot().is_none() {
            break;
        }
        assert!(!table.status().ramp_reflex_lit);
        table.tick();
    }
    assert!(table.status().ramp_reflex_lit);

    let mut table = launch(0.0, (233, Side::Right));
    for _ in 0..500 {
        let before = table.status();
        if table.tick() == Some(TableEvent::Shot(Shot::LaunchRamp)) {
            assert!(before.ramp_reflex_lit);
            assert_eq!(table.status().score - before.score, 25_000);
            return;
        }
    }
    panic!("missed the lit ramp");
}

fn orbit_exit(divert: bool) -> Table {
    let mut table = launch(0., (238, Side::Right));
    enter(&mut table, Shot::Orbit);
    table.set_flipper(Side::Left, divert);
    assert!((0..120).any(|_| {
        table.tick();
        table.active_shot().is_none()
    }));
    let (x, y) = table.position();
    let gate = if divert {
        pinball_core::ORBIT_GATE
    } else {
        (176., 40.)
    };
    // Up to three free substeps follow the release within this tick.
    assert!((x - gate.0).hypot(y - gate.1) < 4.);
    assert!(x >= gate.0 && y >= gate.1);
    assert_eq!(table.status().multiplier, 1);
    assert!(table.upcoming_gate().is_none());
    for _ in 0..110 {
        table.tick();
    }
    table
}

fn check_orbit_catch(mut table: Table, multiplier: u64, side: Side) {
    for _ in 0..410 {
        table.tick();
    }
    assert_eq!(table.status().multiplier, multiplier);
    assert!(table.is_live());
    assert_eq!(table.position().0, table.flippers()[side as usize].pivot.0);
}

#[test]
fn default_orbit_earns_a_lane_and_returns_to_the_right() {
    use pinball_core::Spot;
    let table = orbit_exit(false);
    assert!(table.status().lane_lit(TableEvent::Reentry(Spot::Top)));
    check_orbit_catch(table, 1, Side::Right);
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
    check_orbit_catch(table, 2, Side::Left);
}
