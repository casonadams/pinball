use pinball_core::{
    HEIGHT, ORBIT_GATE, SHOT_PATHS, Shot,
    Shot::{GreenWormhole, Hyperspace, LaunchRamp, Orbit, RedWormhole, YellowWormhole},
    Side::{self, Left, Right},
    TableEvent,
};

use super::{advance, earn, enter, from_catch, launch};

#[test]
fn either_catch_has_a_full_refill_before_expiry_and_again_when_empty() {
    use pinball_core::{FuelRollover, Lane, TICKS_PER_SECOND, Table};
    for (side, other, rolls, shot, refill) in [
        (
            Left,
            Right,
            70..=74,
            Hyperspace,
            TableEvent::Refuel(FuelRollover::Full),
        ),
        (
            Right,
            Left,
            54..=58,
            LaunchRamp,
            TableEvent::Lane(Lane::Bonus),
        ),
    ] {
        let mut catch = Table::default();
        if side == Left {
            catch.set_flipper(Left, true);
        }
        catch.launch(1.);
        catch.set_flipper(side, true);
        for seconds in [3, 0] {
            let wait = catch.status().fuel_seconds - seconds;
            advance(&mut catch, (wait * TICKS_PER_SECOND) as usize);
            assert_eq!(catch.status().fuel_seconds, seconds);
            for roll in rolls.clone() {
                let mut ball = catch;
                ball.set_flipper(side, false);
                advance(&mut ball, roll);
                ball.set_flipper(side, true);
                enter(&mut ball, shot);
                // Let a player react to the gate cue during the climb.
                advance(&mut ball, 36);
                ball.set_flipper(other, true);
                let reached = (0..300).any(|_| {
                    if seconds > 0 {
                        assert!(ball.status().fuel_seconds > 0);
                    }
                    ball.tick() == Some(refill)
                });
                assert!(reached, "missed {refill:?} from {side:?} at {roll}");
                assert_eq!(ball.status().fuel_seconds, 33, "{side:?} at {roll}");
                advance(&mut ball, 400);
                let (x, y) = ball.flippers()[other as usize].pivot;
                let (bx, by) = ball.position();
                assert!((x - bx).abs() < 10. && (y - by).abs() < 20.);
            }
        }
    }
}

#[test]
fn rim_and_reverse_passes_reach_the_field_beyond_the_numbered_pockets() {
    for (shot, ms, delay, ticks) in [
        (YellowWormhole, 0, 268, 55),
        (RedWormhole, 538, 350, 55),
        (GreenWormhole, 3, 259, 118),
    ] {
        let path = SHOT_PATHS.iter().find(|p| p.shot == shot).unwrap();
        let mut table = launch(ms as f32 / 1000. / 0.85, (delay, Right));
        let mut closest = f32::INFINITY;
        for _ in 0..ticks {
            assert_ne!(table.tick(), Some(TableEvent::Shot(shot)));
            assert_eq!(table.active_shot(), None);
            let (x, y) = table.position();
            closest = closest.min((x - path.mouth.0).hypot(y - path.mouth.1));
        }
        assert!(closest < path.radius, "{shot:?}");
        if shot == YellowWormhole {
            // The fast shot crosses inside the opening and skips the far lip.
            assert!(closest < pinball_core::RADIUS);
        }
        assert!((table.position().1 - path.mouth.1).abs() > 40.);
        let contact = table.tick().expect("no contact beyond the pocket");
        if shot == RedWormhole {
            assert_eq!(
                contact,
                TableEvent::Target(pinball_core::Target {
                    bank: pinball_core::TargetBank::RightHazard,
                    spot: pinball_core::Spot::Bottom,
                })
            );
        }
    }
}

#[test]
fn a_ball_that_barely_clears_orbit_rolls_through_all_three_gate_settings() {
    // On this glancing backhand the ball used to stop between the crest
    // switch and the diverter, beyond the reach of a nudge.
    let mut start = launch(0.565 / 0.85, (351, Left));
    enter(&mut start, Orbit);
    for (left, right) in [(false, true), (true, false), (false, false)] {
        let mut table = start;
        table.set_flipper(Left, left);
        table.set_flipper(Right, right);
        let mut awards = 0;
        for _ in 0..360 {
            awards += usize::from(table.tick() == Some(TableEvent::Shot(Orbit)));
            if table.active_shot().is_none() {
                break;
            }
        }
        assert_eq!(awards, 1);
        assert_eq!(table.active_shot(), None);
        let exit = SHOT_PATHS.iter().find(|p| p.shot == Orbit).unwrap().exit;
        let (x, y) = if right { exit } else { ORBIT_GATE };
        let (bx, by) = table.position();
        assert!((x - bx).hypot(y - by) < 6.);
    }
}

#[test]
fn each_number_has_a_repeatable_backhand_from_a_settled_catch() {
    for (side, shot, window) in [
        (Left, YellowWormhole, 29..=31),
        (Right, RedWormhole, 29..=31),
        (Left, GreenWormhole, 35..=36),
    ] {
        for roll in window {
            let (mut table, _) = earn(from_catch(side, roll), shot);
            assert_eq!(table.pocket_exit(), Some(shot));
            advance(&mut table, 250);
            let x = table.flippers()[side as usize].pivot.0;
            assert!((table.position().0 - x).abs() < 6., "{shot:?}");
        }
    }
    // A late forehand from the right can also make the upper pocket.
    earn(from_catch(Right, 69), GreenWormhole);
}

#[test]
fn a_late_flip_after_pocket_one_can_clear_two_and_reach_the_upper_bank() {
    // A player flipping at the same height on every return could keep
    // alternating 1 and 2 for the whole ball. Sample at 60 Hz, as in play.
    let mut table = launch(0.017 / 0.85, (270, Right));
    advance(&mut table, 14);
    table.set_flipper(Right, false);
    let (mut table, _) = earn(table, YellowWormhole);
    assert_eq!(table.pocket_exit(), Some(YellowWormhole));
    let low = table.flippers()[0].pivot.1 + 8.;
    for _ in 0..70 {
        if table.position().1 >= low {
            break;
        }
        advance(&mut table, 2);
    }
    assert!(table.position().1 >= low);
    table.set_flipper(Left, true);
    for tick in 0..90 {
        if tick == 14 {
            table.set_flipper(Left, false);
        }
        let event = table.tick();
        assert_eq!(table.active_shot(), None);
        if let Some(TableEvent::Target(target)) = event {
            assert_eq!(target.bank, pinball_core::TargetBank::Booster);
            assert!(table.position().1 < HEIGHT / 3.);
            return;
        }
    }
    panic!("The second shot missed the upper right boosters");
}

#[test]
fn the_number_two_backhand_can_be_caught_on_the_left_when_three_is_lit() {
    let mut table = pinball_core::Table::default();
    table.launch(1.);
    table.set_flipper(Right, true);
    advance(&mut table, 600);
    assert_eq!(table.status().wormhole_destination, Some(GreenWormhole));
    table.set_flipper(Right, false);
    advance(&mut table, 30);
    table.set_flipper(Right, true);
    let (mut table, points) = earn(table, RedWormhole);
    assert_eq!(points, 7_500);
    assert_eq!(table.active_shot(), Some(RedWormhole));
    assert_eq!(table.pocket_exit(), Some(GreenWormhole));
    table.set_flipper(Left, true);
    table.set_flipper(Right, false);
    advance(&mut table, 300);
    let caught = table.position();
    assert!((caught.0 - table.flippers()[0].pivot.0).abs() < 6.);
    advance(&mut table, 12);
    assert_eq!(table.position(), caught);
}

#[test]
fn both_flippers_can_reach_the_upper_third_without_a_capture_or_deflection() {
    for (side, roll) in [(Right, 45), (Left, 60), (Right, 68)] {
        let mut table = from_catch(side, roll);
        for _ in 0..75 {
            let event = table.tick();
            assert!(matches!(
                event,
                None | Some(
                    TableEvent::Spinner(_)
                        | TableEvent::Refuel(_)
                        | TableEvent::Lane(pinball_core::Lane::Launch(_))
                )
            ));
            assert_eq!(table.active_shot(), None);
            if table.position().1 < HEIGHT / 3. {
                break;
            }
        }
        assert!(table.position().1 < HEIGHT / 3., "{side:?} {roll}");
    }
}

#[test]
fn the_blue_and_tip_marks_allow_a_frame_either_side_at_sixty_hz() {
    for (side, mark, shot) in [
        (Right, 56, LaunchRamp),
        (Left, 56, LaunchRamp),
        (Right, 72, Orbit),
        (Left, 72, Hyperspace),
    ] {
        for roll in mark - 2..=mark + 2 {
            let mut table = from_catch(side, roll);
            enter(&mut table, shot);
            check_crest_and_return(table, shot);
        }
    }
}

fn check_crest_and_return(mut table: pinball_core::Table, shot: Shot) {
    let path = SHOT_PATHS.iter().find(|p| p.shot == shot).unwrap();
    let top = (0..=path.deck.len())
        .map(|i| path.height(i))
        .fold(0., f32::max);
    let mut credited = false;
    for _ in 0..240 {
        let last = table.elevation();
        let event = table.tick();
        assert!(!table.rolling_back());
        let height = table.elevation();
        if let Some(event) = event {
            assert_eq!(event, TableEvent::Shot(shot));
            assert!(!credited && (top - height).abs() < 0.5);
            credited = true;
        } else if credited {
            assert!(height <= last);
        } else {
            assert!(height >= last);
        }
        if table.active_shot().is_none() {
            break;
        }
    }
    assert!(credited && top > 10.);
    assert_eq!(table.active_shot(), None);
    assert_eq!(table.elevation(), 0.);
}

fn short_shot(side: Side, roll: usize, shot: Shot) -> f32 {
    let mut table = from_catch(side, roll);
    enter(&mut table, shot);
    let before = table.status();
    let mut high = 0.0_f32;
    let mut reversed = false;
    let catch = match (shot, side) {
        (Orbit, _) | (LaunchRamp, Right) => Left,
        _ => Right,
    };
    for _ in 0..180 {
        let last = table.elevation();
        assert_eq!(table.tick(), None);
        high = high.max(table.elevation());
        if table.rolling_back() {
            assert_eq!(table.rollback_side(), Some(catch));
            assert!(table.upcoming_gate().is_none());
            reversed = true;
            table.set_flipper(catch, true);
        }
        if reversed {
            assert!(table.elevation() <= last + 0.01);
        }
        if table.active_shot().is_none() {
            break;
        }
    }
    assert!(reversed && high > 0.);
    assert_eq!(table.elevation(), 0.);
    assert_eq!(table.active_shot(), None);
    let after = table.status();
    assert_eq!(before.score, after.score);
    assert!(after.fuel_seconds <= before.fuel_seconds);
    assert_eq!(before.mission, after.mission);
    assert_eq!(before.combo, after.combo);
    assert!(!after.ramp_reflex_lit && !after.hyperspace_reflex_lit);
    advance(&mut table, 220);
    let x = table.flippers()[catch as usize].pivot.0;
    assert!((table.position().0 - x).abs() < 6.);
    high
}

#[test]
fn a_short_climb_reverses_at_a_speed_dependent_height_and_can_be_caught() {
    assert!(short_shot(Right, 32, Hyperspace) < short_shot(Right, 34, Hyperspace));
    assert!(short_shot(Left, 32, Orbit) < 5.);
    let left = short_shot(Left, 53, LaunchRamp);
    let right = short_shot(Right, 53, LaunchRamp);
    assert!((25.0..30.0).contains(&left));
    assert!((left - right).abs() < 0.01);
}
