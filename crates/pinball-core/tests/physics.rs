use pinball_core::{CENTER_X, FLIPPER_RADIUS, LAUNCH_X, Nudge, RADIUS, Side, Table};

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
fn skill_switches_feed_the_near_or_far_arm_without_a_second_flip() {
    use pinball_core::{Side::*, SkillLevel::*};
    for (ms, level, arm) in [
        (0, One, Right),
        (120, Two, Right),
        (160, Three, Left),
        (230, Three, Left),
        (290, Four, Left),
        (350, Five, Left),
        (420, Six, Left),
    ] {
        let mut table = Table::default();
        table.launch(ms as f32 / 850.);
        table.set_flipper(arm, true);
        tick(&mut table, 450);
        let held = table.position();
        assert_eq!(table.status().skill_shot, Some(level));
        assert_eq!(level.return_side(), arm);
        let pivot = table.flippers()[arm as usize].pivot;
        assert!(
            (held.0 - pivot.0).abs() < 6. && (held.1 - pivot.1).abs() < 20.,
            "{ms} {held:?}"
        );
        tick(&mut table, 40);
        assert_eq!(table.position(), held);
    }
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
        Side::Left => (0.442 / 0.85, 393),
        Side::Right => (0.0, 253),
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
            assert!((next_x - CENTER_X).abs() < (x - CENTER_X).abs());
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
            assert!(table.is_live() && table.position().1 > 480.0);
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
        let distance = (x - 214.0).hypot(y - 62.0);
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
        assert!(contact_y > 500.0);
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
    tick(&mut idle, 481);
    let (x, y) = idle.position();
    let tip = idle.flippers()[1].tip;
    assert!(idle.is_live() && x < tip.0 - FLIPPER_RADIUS - RADIUS && y > tip.1);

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
    for charge in [
        0.286,
        0.831 / 0.85,
        0.170 / 0.85,
        0.541 / 0.85,
        0.611 / 0.85,
        0.849 / 0.85,
        0.429 / 0.85,
    ] {
        let mut table = Table::default();
        table.launch(charge);
        tick(&mut table, 1_800);
        assert!(!table.is_live(), "stalled at {:?}", table.position());
        assert!(!table.status().tilted);
        assert!((1..100_000).contains(&table.status().score));
    }
}

#[test]
fn a_cradled_ball_waits_for_a_release_even_after_the_rescue_interval() {
    let mut table = Table::default();
    table.set_flipper(Side::Right, true);
    table.launch(0.071);
    tick(&mut table, 1_200);
    let (x, y) = table.position();
    assert!(x > 200.0 && y > 480.0);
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
    for (side, ms, gate_tick) in [(Side::Left, 430, 371), (Side::Right, 442, 218)] {
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        tick(&mut table, gate_tick - 1);
        let before = table.status();
        let lamp = TableEvent::Lane(Lane::Out(side));
        assert!(before.lane_lit(lamp));
        table.tick();
        let (x, y) = table.position();
        assert!((x < 30. && side == Side::Left) || (x > 354. && side == Side::Right));
        assert_eq!(table.status().score - before.score, 20_000);
        assert!(!table.status().lane_lit(lamp));
        tick(&mut table, 10);
        assert!(table.position().1 < y - 35.);
        // The deflector carries the return across the table. The
        // opposite arm can catch it, even if the near arm stays down.
        let other = if side == Side::Left {
            Side::Right
        } else {
            Side::Left
        };
        table.set_flipper(other, true);
        tick(&mut table, 340);
        assert_on_face(&table, other);
        assert!(!table.status().lane_lit(lamp));
    }
}

#[test]
fn a_second_pass_through_the_spent_outlane_scores_then_drains() {
    use pinball_core::{Lane, TableEvent};
    let out = TableEvent::Lane(Lane::Out(Side::Left));
    let mut table = Table::default();
    table.launch(0.430 / 0.85);
    tick(&mut table, 574);
    assert!(!table.status().lane_lit(out));
    table.set_flipper(Side::Right, true);
    for _ in 0..260 {
        let score = table.status().score;
        if table.tick() == Some(out) {
            assert_eq!(table.status().score, score + 20_000);
            assert!(table.position().1 >= 507.);
            tick(&mut table, 50);
            assert!(!table.is_live());
            return;
        }
    }
    panic!("Ball missed the spent switch");
}

#[test]
fn free_ball_can_bank_wide_of_orbit_and_return_to_the_fuel_strip() {
    let mut table = Table::default();
    table.launch(0.460 / 0.85);
    let mut banked = false;
    for _ in 0..750 {
        let hit = table.tick();
        let (x, y) = table.position();
        if x < 18. && y < 270. {
            assert!(table.active_shot().is_none());
            banked = true;
        }
        if let Some(pinball_core::TableEvent::Refuel(_)) = hit {
            assert!(banked && x > 50. && y >= 254.);
            return;
        }
    }
    panic!("No return from the outer bank");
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
    // This opening stalls at the Medal bank. A quiet lift must not
    // turn into repeated scoring kicks, and can still be caught.
    let mut table = Table::default();
    table.launch(0.7782 / 0.85);
    tick(&mut table, 500);
    let score = table.status().score;
    assert!((0..390).any(|_| {
        table.tick();
        table.recovering()
    }));
    let mut catch = table;
    catch.set_flipper(Side::Right, true);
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
    assert_on_face(&catch, Side::Right);
}
