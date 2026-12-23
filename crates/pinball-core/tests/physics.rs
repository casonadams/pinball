use pinball_core::{CENTER_X, FLIPPER_RADIUS, LAUNCH_X, Nudge, RADIUS, Side, Table};

#[path = "physics/launcher.rs"]
mod launcher;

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
        Side::Left => (0.200 / 0.85, 325),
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
    tick(&mut table, 255);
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
    tick(&mut idle, 345);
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
    for (side, ms, gate_tick) in [(Side::Left, 486, 409), (Side::Right, 434, 322)] {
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
    use Side::{Left, Right};
    use pinball_core::{Lane, TableEvent};

    // Alternate two short backhands. Each kickback feeds the other arm.
    let mut table = Table::default();
    table.launch(0.);
    table.set_flipper(Right, true);
    tick(&mut table, 420);
    for (arm, catch) in [(Right, Left), (Left, Right)] {
        table.set_flipper(arm, false);
        tick(&mut table, 28);
        table.set_flipper(arm, true);
        tick(&mut table, 215);
        table.set_flipper(arm, false);
        table.set_flipper(catch, true);
        tick(&mut table, 350);
        assert_on_face(&table, catch);
        assert!(!table.status().lane_lit(TableEvent::Lane(Lane::Out(arm))));
    }
    let out = TableEvent::Lane(Lane::Out(Right));
    table.set_flipper(Right, false);
    tick(&mut table, 28);
    table.set_flipper(Right, true);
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
    table.launch(0.438 / 0.85);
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
fn slow_balls_roll_off_both_medal_seams_without_needing_a_lift() {
    use Side::{Left, Right};
    use pinball_core::{TableEvent, TargetBank};

    // Each of these pulls previously left a stationary ball between
    // two gold plates. Let it roll clear without any flipper or nudge.
    for (ms, side, delay) in [
        (541.3, Right, 0),
        (669.7, Right, 0),
        (772.1, Left, 14),
        (810.7, Right, 0),
    ] {
        let mut table = Table::default();
        table.launch(ms / 1000. / 0.85);
        let mut hit = false;
        for _ in 0..6 * pinball_core::TICKS_PER_SECOND {
            if let Some(TableEvent::Target(target)) = table.tick() {
                hit |= target.bank == TargetBank::Medal;
            }
            assert!(!table.recovering(), "{ms} ms");
            if hit && table.position().1 > 416. {
                break;
            }
        }
        assert!(
            hit && table.is_live() && table.position().1 > 416.,
            "{ms} ms"
        );
        let mut catch = table;
        tick(&mut table, 150);
        assert!(!table.is_live());
        tick(&mut catch, delay);
        catch.set_flipper(side, true);
        tick(&mut catch, 720);
        assert!(catch.is_live());
        assert_on_face(&catch, side);
    }
}

#[test]
fn a_slow_bank_above_the_multiplier_rolls_back_to_the_left() {
    use Side::{Left, Right};
    use pinball_core::{Spot, TableEvent, TargetBank};

    // The fifth shot banks off the left wall and used to stop above blue.
    let mut table = Table::default();
    table.launch(0.016 / 0.85);
    let mut now = 0;
    for (at, arm) in [
        (272, Right),
        (632, Right),
        (738, Left),
        (1154, Left),
        (1298, Left),
    ] {
        tick(&mut table, at - now);
        table.set_flipper(arm, true);
        tick(&mut table, 14);
        table.set_flipper(arm, false);
        now = at + 14;
    }
    let mut above_blue = false;
    for _ in 0..540 {
        if let Some(TableEvent::Target(target)) = table.tick() {
            above_blue |= target.bank == TargetBank::Multiplier
                && target.spot == Spot::Top
                && table.position().1 < 80.;
        }
        assert!(!table.recovering());
        if above_blue && table.position().1 > 416. {
            break;
        }
    }
    assert!(above_blue && table.is_live() && table.position().1 > 416.);
    table.set_flipper(Left, true);
    tick(&mut table, 400);
    assert_on_face(&table, Left);
}
