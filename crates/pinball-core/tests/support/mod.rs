use pinball_core::{Run, Shot, Spot, TableEvent, Target, TargetBank};

pub fn complete_bank(run: &mut Run, bank: TargetBank) {
    for spot in [Spot::Top, Spot::Middle, Spot::Bottom] {
        run.hit(TableEvent::Target(Target { bank, spot }));
    }
}

pub fn shot_award(run: &mut Run, shot: Shot) -> u64 {
    let before = run.status().score;
    run.hit(TableEvent::Shot(shot));
    run.status().score - before
}
