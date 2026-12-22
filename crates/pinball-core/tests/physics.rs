use pinball_core::{FLIPPER_RADIUS, LAUNCH_X, Nudge, RADIUS, Side, Table, WIDTH};

#[test]
fn stronger_launch_travels_farther() {
    let mut soft = Table::default();
    let mut hard = Table::default();
    soft.launch(0.1);
    hard.launch(0.9);
    tick(&mut soft, 24);
    tick(&mut hard, 24);
    assert!(hard.position().1 + 40.0 < soft.position().1);
}

#[test]
fn launching_again_does_not_change_a_live_balls_trajectory() {
    let mut original = Table::default();
    original.launch(0.9);
    let mut relaunched = original;
    relaunched.launch(0.0);
    tick(&mut original, 24);
    tick(&mut relaunched, 24);
    assert_eq!(original.position(), relaunched.position());
}

#[test]
fn flippers_hold_and_release_independently() {
    let mut table = Table::default();
    table.set_flipper(Side::Left, true);
    table.set_flipper(Side::Right, true);
    let [left, right] = table.flippers();
    assert!(left.tip.1 < left.pivot.1);
    assert!(right.tip.1 < right.pivot.1);

    table.set_flipper(Side::Left, false);
    let [left, right] = table.flippers();
    assert!(left.tip.1 > left.pivot.1);
    assert!(right.tip.1 < right.pivot.1);
}

fn aimed_return(side: Side, held: bool) -> Table {
    let mut table = Table::default();
    let (charge, arrival) = match side {
        Side::Left => (0.442 / 0.85, 345),
        Side::Right => (0.0, 205),
    };
    table.launch(charge);
    table.set_flipper(side, held);
    tick(&mut table, arrival);
    table
}

fn assert_on_face(table: &Table, side: Side) {
    let bat = table.flippers()[side as usize];
    let (x, y) = table.position();
    let (dx, dy) = (bat.tip.0 - bat.pivot.0, bat.tip.1 - bat.pivot.1);
    let (bx, by) = (x - bat.pivot.0, y - bat.pivot.1);
    let length = dx.hypot(dy);
    let along = (bx * dx + by * dy) / length;
    let height = (bx * dy - by * dx) * dx.signum() / length;
    assert!((0.0..length).contains(&along), "{side:?} missed the face");
    assert!(
        (height - RADIUS - FLIPPER_RADIUS).abs() < 0.01,
        "{side:?} clearance {height}"
    );
}

#[test]
fn fast_returns_roll_down_idle_flippers_and_drain_without_a_rebound() {
    for side in [Side::Left, Side::Right] {
        let mut table = aimed_return(side, false);
        for _ in 0..6 {
            assert_on_face(&table, side);
            let (x, y) = table.position();
            table.tick();
            let (next_x, next_y) = table.position();
            assert!(next_y > y);
            assert!((next_x - WIDTH / 2.0).abs() < (x - WIDTH / 2.0).abs());
        }
        tick(&mut table, 100);
        assert!(!table.is_live());
    }
}

#[test]
fn holding_either_flipper_early_catches_a_return_without_kicking_it() {
    for side in [Side::Left, Side::Right] {
        let mut table = aimed_return(side, true);
        assert_on_face(&table, side);
        let score = table.status().score;
        for _ in 0..500 {
            table.set_flipper(side, true);
            table.tick();
            assert!(table.is_live() && table.position().1 > 370.0);
        }
        assert_eq!(table.status().score, score);
        assert_on_face(&table, side);
        let (x, y) = table.position();
        let pivot = table.flippers()[side as usize].pivot;
        assert!((x - pivot.0).abs() < FLIPPER_RADIUS && y < pivot.1);
        tick(&mut table, 240);
        assert!((x - table.position().0).hypot(y - table.position().1) < 0.05);
    }
}

#[test]
fn nudging_changes_the_direction_of_a_live_ball_only() {
    let mut table = Table::default();
    table.nudge(Nudge::Up);
    assert!(!table.is_live());
    assert_eq!(table.status().nudges, 0);
    table.launch(1.0);
    tick(&mut table, 230);
    assert!(table.position().0 < LAUNCH_X);

    let after_nudge = |direction| {
        let mut nudged = table;
        nudged.nudge(direction);
        tick(&mut nudged, 10);
        assert_eq!(nudged.status().nudges, 1);
        nudged.position()
    };
    let mut free = table;
    tick(&mut free, 10);
    let (x, y) = free.position();
    assert!(after_nudge(Nudge::Left).0 < x - 4.0);
    assert!(after_nudge(Nudge::Up).1 < y - 4.0);
    assert!(after_nudge(Nudge::Right).0 > x + 4.0);
}

#[test]
fn ball_returns_after_drain() {
    let mut table = Table::default();
    let ready = table.position();
    table.launch(0.1);
    assert!(table.is_live());
    tick(&mut table, 1_800);
    assert!(!table.is_live());
    assert_eq!(table.position(), ready);
    table.launch(0.5);
    assert!(table.is_live());
}

#[test]
fn full_charge_reaches_an_attack_bumper_and_rebounds() {
    let mut table = Table::default();
    table.launch(1.0);
    let mut nearest = f32::INFINITY;
    let hit_then_separated = (0..210).any(|_| {
        table.tick();
        let (x, y) = table.position();
        let distance = (x - 233.0).hypot(y - 90.0);
        nearest = nearest.min(distance);
        (18.9..=21.0).contains(&nearest) && distance > 32.0 && table.is_live()
    });
    assert!(hit_then_separated, "nearest approach was {nearest}");
}

fn tick(table: &mut Table, count: usize) {
    for _ in 0..count {
        table.tick();
    }
}

#[test]
fn a_late_press_sweeps_the_ball_up_instead_of_skipping_through_it() {
    for side in [Side::Left, Side::Right] {
        let mut table = aimed_return(side, false);
        assert_on_face(&table, side);
        let (_, contact_y) = table.position();
        assert!(contact_y > 410.0);
        let resting = table.flippers()[side as usize].tip.1;
        table.set_flipper(side, true);
        let mut tip_y = table.flippers()[side as usize].tip.1;
        assert!(tip_y < resting && resting - tip_y < pinball_core::RADIUS);
        table.set_flipper(side, false);
        table.set_flipper(side, true);
        assert_eq!(table.flippers()[side as usize].tip.1, tip_y);
        for _ in 0..4 {
            table.tick();
            let tip = table.flippers()[side as usize].tip;
            assert!(tip.1 < tip_y && tip_y - tip.1 <= 12.0);
            tip_y = tip.1;
        }
        tick(&mut table, 6);
        assert!(table.is_live() && table.position().1 < contact_y - 35.0);
    }
}

#[test]
fn releasing_a_catch_allows_a_stronger_shot_farther_out_on_the_arm() {
    let mut caught = aimed_return(Side::Right, true);
    tick(&mut caught, 500);
    caught.set_flipper(Side::Right, false);
    let shoot = |delay| {
        let mut table = caught;
        tick(&mut table, delay);
        assert_on_face(&table, Side::Right);
        let (x, y) = table.position();
        assert!(y > caught.position().1);
        table.set_flipper(Side::Right, true);
        tick(&mut table, 10);
        assert!(table.is_live());
        (x, y - table.position().1)
    };
    let (near_x, near_lift) = shoot(20);
    let (far_x, far_lift) = shoot(60);
    assert!(far_x < near_x - 30.0);
    assert!(near_lift > 15.0 && far_lift > 2.0 * near_lift);
}

#[test]
fn a_flip_after_the_ball_clears_the_tip_cannot_save_it() {
    let mut idle = Table::default();
    idle.launch(1.0);
    tick(&mut idle, 420);
    let (x, y) = idle.position();
    let tip = idle.flippers()[1].tip;
    assert!(idle.is_live() && x < tip.0 - FLIPPER_RADIUS - RADIUS && y > 440.0);

    let mut late = idle;
    late.set_flipper(Side::Right, true);
    for _ in 0..60 {
        idle.tick();
        late.tick();
        assert_eq!(late.position(), idle.position());
        if !idle.is_live() {
            break;
        }
    }
    assert!(!idle.is_live() && !late.is_live());
}

#[test]
fn unassisted_launches_escape_the_former_scoring_traps() {
    for charge in [0.286, 0.831 / 0.85, 0.170 / 0.85, 0.541 / 0.85] {
        let mut table = Table::default();
        table.launch(charge);
        tick(&mut table, 1_800);
        assert!(!table.is_live(), "stalled at {:?}", table.position());
        assert!(!table.status().tilted);
        assert!(table.status().score < 100_000);
    }
}

#[test]
fn a_cradled_ball_waits_for_a_release_even_after_the_rescue_interval() {
    let mut table = Table::default();
    table.set_flipper(Side::Right, true);
    table.launch(0.071);
    tick(&mut table, 1_200);
    let (x, y) = table.position();
    assert!(x > 200.0 && y > 390.0);
    tick(&mut table, 800);
    let (held_x, held_y) = table.position();
    assert!((held_x - x).hypot(held_y - y) < 1.0);
    table.set_flipper(Side::Right, false);
    tick(&mut table, 150);
    assert!(!table.is_live());
}

#[test]
fn both_outlanes_kick_a_real_ball_back_up_once() {
    use pinball_core::{Lane, TableEvent};
    for (side, ms, gate_tick) in [(Side::Left, 529, 276), (Side::Right, 751, 132)] {
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        for elapsed in 0..gate_tick - 1 {
            if side == Side::Left && matches!(elapsed, 162 | 178) {
                table.set_flipper(Side::Right, elapsed == 162);
            }
            table.tick();
        }
        let before = table.status();
        let lamp = TableEvent::Lane(Lane::Out(side));
        assert!(before.lane_lit(lamp));
        table.tick();
        let (x, y) = table.position();
        assert!((x < 30. && side == Side::Left) || (x > 247. && side == Side::Right));
        assert_eq!(table.status().score - before.score, 20_000);
        assert!(!table.status().lane_lit(lamp));
        tick(&mut table, 10);
        assert!(table.position().1 < y - 35.);
        if side == Side::Left {
            // The very same ball comes back through the spent kickback.
            tick(&mut table, 131);
            let score = table.status().score;
            table.tick();
            assert_eq!(table.status().score, score + 20_000);
            assert!(table.position().1 >= 417.);
            tick(&mut table, 32);
            assert!(!table.is_live());
        }
    }
}

#[test]
fn a_free_ball_cannot_reenter_the_plunger_channel() {
    use pinball_core::{LANE_EXIT_Y, LAUNCH_RAIL};
    let rail = LAUNCH_RAIL[1].0;
    for ms in [0, 238, 421, 450, 529, 558, 610, 759, 780, 804, 831, 850] {
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        let mut cleared = false;
        for _ in 0..1800 {
            table.tick();
            if !table.is_live() {
                break;
            }
            cleared |= table.status().ball_save;
            let (x, y) = table.position();
            if cleared && table.active_shot().is_none() && !table.recovering() && y >= LANE_EXIT_Y {
                assert!(x + RADIUS <= rail, "launch {ms} crossed at ({x}, {y})");
            }
        }
        assert!(cleared);
    }
}

#[test]
fn a_wedged_ball_is_lifted_without_points_and_the_return_is_catchable() {
    // A played rally wedges the ball in the multiplier bank. This replay
    // also catches a change from a quiet lift to repeated scoring kicks.
    use Side::{Left as L, Right as R};
    let mut table = Table::default();
    table.launch(0.455 / 0.85);
    let mut elapsed = 0;
    for (at, side) in [
        (390, R),
        (568, L),
        (756, R),
        (932, R),
        (988, R),
        (1058, R),
        (1342, R),
        (1372, R),
        (1538, L),
        (1568, L),
        (1668, R),
        (1940, R),
        (2132, R),
        (2302, R),
        (2332, R),
        (2390, R),
        (2432, R),
        (2628, L),
        (2846, L),
    ] {
        tick(&mut table, at - elapsed);
        table.set_flipper(side, true);
        tick(&mut table, 14);
        table.set_flipper(side, false);
        elapsed = at + 14;
    }
    tick(&mut table, 340);
    let score = table.status().score;
    assert!((0..390).any(|_| {
        table.tick();
        table.recovering()
    }));
    let mut catch = table;
    catch.set_flipper(R, true);
    for _ in 0..100 {
        if !table.recovering() {
            break;
        }
        table.tick();
        catch.tick();
        assert_eq!(table.status().score, score);
    }
    assert!(!table.recovering());
    tick(&mut table, 300);
    tick(&mut catch, 300);
    assert!(!table.is_live());
    assert!(catch.is_live());
    assert_on_face(&catch, R);
}
