//! Play every tenth of a millisecond from a tap to a full plunge. Test
//! release into the field hands-off, then repeat skill shots with a catch.
use pinball_core::{
    FIELD_WIDTH, LAUNCH_BEND, RADIUS, SkillLevel, TICKS_PER_SECOND, Table, launch_lip,
};

use super::aimed;

fn inside_divider((x, y): (f32, f32)) -> bool {
    let (cx, cy) = LAUNCH_BEND;
    let (lip, bottom) = launch_lip();
    if y >= cy {
        x + RADIUS <= FIELD_WIDTH
    } else if y <= bottom {
        x + RADIUS <= lip
    } else if x < lip {
        (x - lip).hypot(y - bottom) >= RADIUS
    } else {
        (x - cx).hypot(y - cy) + RADIUS <= FIELD_WIDTH - cx
    }
}

fn hands_off(pull: f32) -> (u32, bool) {
    let mut table = Table::default();
    table.launch(pull);
    let mut free = false;
    let mut recovered = false;
    for tick in 1..=20 * TICKS_PER_SECOND {
        table.tick();
        let status = table.status();
        if !table.is_live() {
            assert!(free && status.score > 0, "No scoring pass at {pull}");
            return (tick, recovered);
        }
        free |= status.ball_save;
        recovered |= table.recovering();
        if free && table.active_shot().is_none() && !table.recovering() {
            let pos = table.position();
            assert!(
                inside_divider(pos),
                "Crossed rail at {pull}, {tick}, {pos:?}"
            );
        }
    }
    panic!("Ball still live at {pull}, {:?}", table.position());
}

pub(super) fn report() {
    let mut longest = 0;
    let mut recoveries = 0;
    let mut catches = [0; 2];
    for tenth in 0..=8500 {
        let ms = tenth as f32 / 10.;
        let pull = ms / 1000. / 0.85;
        let (ticks, recovered) = hands_off(pull);
        longest = longest.max(ticks);
        recoveries += u32::from(recovered);
        if let Some(level) = SkillLevel::for_charge(pull) {
            let side = level.return_side();
            let mut table = Table::default();
            table.launch(pull);
            table.set_flipper(side, true);
            let caught =
                aimed::catch(table, side).unwrap_or_else(|| panic!("Missed {side:?} at {ms} ms"));
            assert_eq!(caught.status().skill_shot, Some(level), "{ms} ms");
            catches[side as usize] += 1;
        }
    }
    println!(
        "8501 plunges cleared, scored and drained, {recoveries} automatic recoveries, longest {longest} ticks"
    );
    println!("Skill catches: {} left, {} right", catches[0], catches[1]);
}
