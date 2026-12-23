//! Play both raised returns from a catch, then let the ball run freely
//! through the inlane switch. No synthetic position or velocity is needed.
use pinball_core::{
    CENTER_X, FLIPPER_RADIUS, Lane, RADIUS, Shot,
    Side::{self, Left, Right},
    TICKS_PER_SECOND, Table, TableEvent,
};

use super::{assert_on_face, tick};

const RETURNS: [(Side, usize); 2] = [(Left, 81), (Right, 64)];

fn feed(arm: Side, roll: usize, inlane: Side) -> Table {
    let (pull, shot) = match arm {
        Left => (0.200 / 0.85, Shot::Hyperspace),
        Right => (0., Shot::LaunchRamp),
    };
    let mut t = Table::default();
    t.launch(pull);
    t.set_flipper(arm, true);
    tick(&mut t, 600);
    t.set_flipper(arm, false);
    tick(&mut t, roll);
    t.set_flipper(arm, true);
    assert!((0..120).any(|_| t.tick() == Some(TableEvent::Shot(shot))));
    for _ in 0..240 {
        if arm != inlane || t.active_shot().is_none() {
            t.set_flipper(arm, false);
        }
        if let Some(event) = t.tick() {
            assert_eq!(event, TableEvent::Lane(Lane::Return(inlane)));
            return t;
        }
    }
    panic!("Missed {inlane:?} inlane");
}

#[test]
fn the_guide_and_resting_bat_form_one_continuous_rolling_surface() {
    for (arm, roll) in RETURNS {
        let mut t = feed(arm, roll, arm);
        let bat = t.flippers()[arm as usize];
        let (ax, ay) = bat.pivot;
        let (dx, dy) = (bat.tip.0 - ax, bat.tip.1 - ay);
        let length = dx.hypot(dy);
        let mut previous = None;
        let mut samples = [0; 2];
        for _ in 0..120 {
            let (x, y) = t.position();
            let along = ((x - ax) * dx + (y - ay) * dy) / length;
            if along > length - RADIUS {
                break;
            }
            assert_eq!(t.tick(), None, "unexpected contact in {arm:?} return");
            if along < -length / 2. {
                continue;
            }
            samples[usize::from(along >= 0.)] += 1;
            let height = ((x - ax) * dy - (y - ay) * dx) * dx.signum() / length;
            assert!(
                (height - RADIUS - FLIPPER_RADIUS).abs() < 0.01,
                "{arm:?} at {x}, {y}"
            );
            let (next_x, next_y) = t.position();
            assert!((next_x - CENTER_X).abs() < (x - CENTER_X).abs() && next_y > y);
            let speed = (next_x - x).hypot(next_y - y) * TICKS_PER_SECOND as f32;
            if let Some(last) = previous {
                // No sudden speed loss at the pivot and no kick from an idle bat.
                assert!((0.0..4.).contains(&(speed - last)), "{arm:?} at {x}, {y}");
            }
            previous = Some(speed);
        }
        assert!(samples.iter().all(|&n| n >= 8), "{arm:?} {samples:?}");
        tick(&mut t, 120);
        assert!(!t.is_live());
    }
}

fn roll_to(t: &mut Table, arm: Side, distance: f32) {
    let pivot = t.flippers()[arm as usize].pivot.0;
    let threshold = (pivot - CENTER_X).abs() - distance;
    assert!((0..100).any(|_| {
        t.tick();
        (t.position().0 - CENTER_X).abs() <= threshold
    }));
    assert_on_face(t, arm);
}

#[test]
fn either_return_can_be_caught_or_shot_on_the_fly() {
    for (arm, roll) in RETURNS {
        let mut rolling = feed(arm, roll, arm);
        let mut catch = rolling;
        catch.set_flipper(arm, true);
        tick(&mut catch, 240);
        assert_on_face(&catch, arm);
        let seat = catch.position();
        assert_eq!(seat.0, catch.flippers()[arm as usize].pivot.0);
        tick(&mut catch, 120);
        assert_eq!(catch.position(), seat);

        // Keep the bat down until the ball reaches the middle of its face.
        roll_to(&mut rolling, arm, 30.);
        let pivot = rolling.flippers()[arm as usize].pivot;
        rolling.set_flipper(arm, true);
        tick(&mut rolling, 12);
        assert!(rolling.position().1 < pivot.1 - 50.);
    }
}

fn shoot(mut t: Table, arm: Side) -> Option<Shot> {
    t.set_flipper(arm, true);
    (0..120).find_map(|_| match t.tick() {
        Some(TableEvent::Shot(shot)) => Some(shot),
        _ => None,
    })
}

#[test]
fn the_same_two_marks_work_for_fast_and_slow_returns_from_the_ramp() {
    // The ball reaches the near edge of blue about halfway across the
    // lowered arm. Three quarters of the way across, it has passed blue.
    for (arm, later, rolls) in [
        (Right, Shot::Orbit, 62..=67),
        (Left, Shot::Hyperspace, 63..=67),
    ] {
        for roll in rolls {
            let mut t = feed(Right, roll, arm);
            roll_to(&mut t, arm, 28.);
            assert_eq!(shoot(t, arm), Some(Shot::LaunchRamp));
            roll_to(&mut t, arm, 43.);
            assert_eq!(shoot(t, arm), Some(later));
        }
    }
}

#[test]
fn timing_the_same_rolling_return_selects_two_different_ramps() {
    // Release the right bat at the crest to take the left return. Four
    // ticks farther down the left face, the ball can reach Hyperspace.
    let incoming = feed(Right, 64, Left);
    for (delay, target) in [(47, Shot::LaunchRamp), (51, Shot::Hyperspace)] {
        let mut t = incoming;
        tick(&mut t, delay);
        assert_on_face(&t, Left);
        assert_eq!(shoot(t, Left), Some(target));
    }
}
