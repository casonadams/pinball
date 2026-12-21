use pinball_core::{LAUNCH_X, Nudge, Side, Table, WIDTH};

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

#[test]
fn either_raised_flipper_returns_an_aimed_ball_upfield() {
    for (side, aim) in [(Side::Left, Nudge::Left), (Side::Right, Nudge::Right)] {
        let mut table = Table::default();
        table.launch(0.45);
        tick(&mut table, 93);
        table.nudge(aim);
        table.set_flipper(side, true);

        let hit = (0..240).find_map(|_| {
            let (x, y) = table.position();
            table.tick();
            let rose = table.is_live() && table.position().1 + 0.75 < y;
            (rose && (386.0..430.0).contains(&y)).then_some(x)
        });
        assert!(
            hit.is_some_and(|x| (x < WIDTH / 2.0) == (side == Side::Left)),
            "shot did not rebound from the {side:?} flipper: {hit:?}"
        );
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
    for (side, delay) in [(Side::Left, 202), (Side::Right, 452)] {
        let mut table = Table::default();
        table.launch(0.0);
        tick(&mut table, delay);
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
