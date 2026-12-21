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
    table.launch(0.45);
    tick(&mut table, 93);
    let (aim, arrival) = match side {
        Side::Left => (Nudge::Left, 200),
        Side::Right => (Nudge::Right, 308),
    };
    table.nudge(aim);
    table.set_flipper(side, held);
    tick(&mut table, arrival - 93);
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
        assert!((x - pivot.0).abs() < RADIUS && y < pivot.1);
    }
}

#[test]
fn nudging_changes_the_direction_of_a_live_ball_only() {
    let mut table = Table::default();
    table.nudge(Nudge::Up);
    assert!(!table.is_live());
    table.launch(0.6);
    tick(&mut table, 85);
    assert!(table.position().0 < LAUNCH_X);

    let mut nudged = table;
    nudged.nudge(Nudge::Right);
    tick(&mut table, 10);
    tick(&mut nudged, 10);
    assert!(nudged.position().0 > table.position().0 + 4.0);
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
fn a_ball_wedged_between_targets_returns_to_play_without_a_scoring_nudge() {
    let mut table = Table::default();
    table.launch(0.286);
    tick(&mut table, 500);
    let (x, y) = table.position();
    let score = table.status().score;
    tick(&mut table, 160);
    assert!((table.position().1 - y).abs() < 1.0);
    tick(&mut table, 140);
    let (after_x, after_y) = table.position();
    assert!((after_x - x).hypot(after_y - y) > 35.0);
    assert_eq!(table.status().score, score);
    assert!(!table.status().tilted);
    tick(&mut table, 750);
    assert!(!table.is_live());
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
