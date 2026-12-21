use std::time::Duration;

use pinball_core::{FrameClock, Mission, MissionStatus, Side, TICKS_PER_SECOND};

#[path = "cadence/replay.rs"]
mod replay;
use replay::{CADENCES, play};

#[test]
fn different_frame_cadences_produce_the_same_mission_and_score_trace() {
    let stroke = Some((194, Side::Right));
    let baseline = play(CADENCES[0], 0.481, stroke);
    assert!(baseline.iter().any(|sample| matches!(
        sample.status.mission,
        MissionStatus::Active {
            mission: Mission::TargetPractice,
            ..
        }
    )));
    for cadence in &CADENCES[1..] {
        assert_eq!(play(cadence, 0.481, stroke), baseline);
    }
}

#[test]
fn a_long_browser_stall_does_not_spend_several_seconds_of_game_time() {
    let mut clock = FrameClock::default();
    assert_eq!(clock.advance(Duration::from_millis(4)), 0);
    assert_eq!(clock.advance(Duration::from_secs(4)), TICKS_PER_SECOND / 20);
    assert_eq!(clock.advance(Duration::from_millis(5)), 1);
}
