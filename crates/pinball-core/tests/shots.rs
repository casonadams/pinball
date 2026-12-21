use pinball_core::{FIXTURES, FixtureKind, Nudge, SHOT_PATHS, Shot, Side, Table};

#[test]
fn playable_shots_capture_once_and_release_to_their_exit() {
    for (shot, charge, flipper, points) in [
        (Shot::LaunchRamp, 0.92, Some((202, Side::Left)), 5_000),
        (Shot::Hyperspace, 0.0, Some((191, Side::Right)), 35_000),
        (Shot::BlackHole, 0.596, Some((193, Side::Right)), 20_000),
        (Shot::YellowWormhole, 0.46, Some((195, Side::Right)), 2_500),
        (Shot::RedWormhole, 1.0, None, 2_500),
        (Shot::GreenWormhole, 0.146, Some((216, Side::Right)), 2_500),
    ] {
        let (mut table, awarded) = enter(shot, charge, flipper);
        assert_eq!(awarded, points, "{shot:?} entry award");
        if shot == Shot::Hyperspace {
            assert!(table.status().skill_shot.is_some());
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
    let mut table = Table::default();
    table.launch(0.206);
    let mut awarded = None;
    for _ in 0..400 {
        let before = table.status();
        table.tick();
        if table.active_shot() == Some(Shot::RedWormhole) {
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
    let (mut table, _) = enter(Shot::LaunchRamp, 0.92, Some((202, Side::Left)));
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

    for (level, charge, flip) in [
        (Full, 0.0, Some((191, Side::Right))),
        (FiveSixths, 0.22, None),
        (TwoThirds, 0.2, None),
        (Half, 0.207, None),
        (OneThird, 0.905, Some((201, Side::Left))),
        (OneSixth, 0.91, Some((199, Side::Left))),
    ] {
        let switch = SENSORS
            .iter()
            .find(|s| s.event == TableEvent::Refuel(level))
            .unwrap();
        let (cx, cy) = switch.center;
        let mut table = launch(charge, flip);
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
    let (mut table, _) = enter(Shot::LaunchRamp, 0.92, Some((202, Side::Left)));
    for _ in 0..150 {
        if table.active_shot().is_none() {
            break;
        }
        assert!(!table.status().ramp_reflex_lit);
        table.tick();
    }
    assert!(table.status().ramp_reflex_lit);

    let mut table = launch(0.075, Some((204, Side::Right)));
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
