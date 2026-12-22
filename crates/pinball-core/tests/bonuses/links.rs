use super::support::{complete_bank, shot_award};
use pinball_core::{Combo, Run, Shot, Side, TICKS_PER_SECOND, Table, TargetBank};

#[test]
fn real_cross_table_returns_link_three_distinct_routes() {
    let mut table = Table::default();
    table.launch(0.307 / 0.85);
    let mut entries = Vec::new();
    for tick in 0..1230 {
        match tick {
            251 | 1166 => table.set_flipper(Side::Right, true),
            259 => table.set_flipper(Side::Left, true),
            758 => {
                table.set_flipper(Side::Left, true);
                table.set_flipper(Side::Right, true);
            }
            700 | 980 => table.set_flipper(Side::Left, false),
            300 | 1100 => table.set_flipper(Side::Right, false),
            _ => {}
        }
        let shot = table.active_shot();
        let score = table.status().score;
        table.tick();
        if let Some(next) = table.active_shot()
            && shot.is_none()
        {
            let after = table.status();
            assert!(after.combo.includes(next));
            entries.push((next, after.score - score));
        }
    }
    assert_eq!(
        entries,
        [
            (Shot::Hyperspace, 35_000),
            (Shot::LaunchRamp, 5_000),
            (Shot::Orbit, 15_000 + Combo::AWARD)
        ]
    );
    assert!(table.status().combo.complete());
}

#[test]
fn only_a_new_route_keeps_the_six_second_window_alive() {
    let mut run = Run::default();
    run.start_ball();
    shot_award(&mut run, Shot::Orbit);
    for _ in 1..6 * TICKS_PER_SECOND {
        run.tick();
    }
    shot_award(&mut run, Shot::Orbit);
    shot_award(&mut run, Shot::BlackHole);
    assert_eq!(run.status().combo.count(), 1);
    assert_eq!(run.status().combo.seconds, 1);
    let mut linked = run;
    run.tick();
    assert_eq!(run.status().combo, Combo::default());
    shot_award(&mut linked, Shot::LaunchRamp);
    assert_eq!(linked.status().combo.seconds, 6);
    assert_eq!(linked.status().combo.count(), 2);
    for _ in 1..6 * TICKS_PER_SECOND {
        linked.tick();
    }
    assert_eq!(shot_award(&mut linked, Shot::Hyperspace), 110_000);
    assert!(linked.status().combo.complete());
    for _ in 0..2 * TICKS_PER_SECOND {
        linked.tick();
    }
    assert_eq!(linked.status().combo, Combo::default());
}

#[test]
fn combo_pays_once_is_flat_and_resets_after_tilt_or_drain() {
    let mut run = Run::default();
    run.start_ball();
    complete_bank(&mut run, TargetBank::Multiplier);
    shot_award(&mut run, Shot::Hyperspace);
    shot_award(&mut run, Shot::Orbit);
    assert_eq!(shot_award(&mut run, Shot::LaunchRamp), 110_000);
    assert_eq!(shot_award(&mut run, Shot::LaunchRamp), 10_000);
    assert_eq!(run.status().combo.count(), 1);
    let mut tilted = run;
    for _ in 0..3 {
        tilted.nudge();
    }
    assert_eq!(tilted.status().combo, Combo::default());
    run.drain();
    assert_eq!(run.status().combo, Combo::default());
}
