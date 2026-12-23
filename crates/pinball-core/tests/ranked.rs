use pinball_core::{
    Lane, Mission, MissionGoal, MissionStatus, Rank, Run, Shot, Side, Spot, TableEvent as E,
    Target, TargetBank as B,
};

const SLOTS: [Spot; 3] = [Spot::Top, Spot::Middle, Spot::Bottom];
fn target(bank: B, spot: Spot) -> E {
    E::Target(Target { bank, spot })
}
fn bank(run: &mut Run, bank: B) {
    for spot in SLOTS {
        run.hit(target(bank, spot));
    }
}
fn clear_launch_lanes(run: &mut Run) {
    for spot in SLOTS {
        assert_eq!(run.status().next_lane(), Some(spot));
        assert_eq!(
            run.status().guides_shot(Shot::LaunchRamp),
            spot == Spot::Top
        );
        run.hit(E::Lane(Lane::Launch(spot)));
    }
    assert_eq!(run.status().mission_stage, 1);
    assert_eq!(run.status().next_lane(), None);
}

fn times(run: &mut Run, event: E, count: u8) {
    for _ in 0..count {
        run.hit(event);
    }
}
fn select(run: &mut Run, slot: Option<Spot>, mission: Mission) {
    if let Some(spot) = slot {
        run.hit(target(B::Mission, spot));
    } else {
        bank(run, B::Mission);
    }
    assert_eq!(run.status().mission, MissionStatus::Ready(mission));
    run.hit(E::Shot(Shot::LaunchRamp));
}
fn completed(run: &Run, mission: Mission, points: u64) {
    assert_eq!(
        run.status().mission,
        MissionStatus::Complete { mission, points }
    );
}
fn cadet(run: &mut Run) {
    for _ in 0..3 {
        select(run, Some(Spot::Bottom), Mission::TargetPractice);
        times(run, E::AttackBumper, 8);
    }
    assert_eq!(run.status().rank, Rank::Ensign);
}
fn secret(run: &mut Run, spot: Option<Spot>) {
    select(run, spot, Mission::Secret);
    let mission = Mission::Secret;
    let opening = mission.objective();
    assert_eq!(opening, "Yellow wormhole");
    let wormholes = [Shot::YellowWormhole, Shot::RedWormhole, Shot::GreenWormhole];
    run.hit(E::Shot(Shot::RedWormhole));
    assert_eq!(run.status().mission_stage, 0);
    for shot in wormholes {
        let step = run.status().mission_stage;
        let instruction = mission.stage_objective(step);
        assert_eq!(instruction, shot.name());
        assert_eq!(run.status().goal(), Some(MissionGoal::Shot(shot)));
        for pocket in wormholes {
            assert_eq!(run.status().guides_shot(pocket), pocket == shot);
        }
        run.hit(E::Shot(shot));
    }
    completed(run, Mission::Secret, 1_500_000);
    assert_eq!(run.status().goal(), None);
    assert!(
        !wormholes
            .into_iter()
            .any(|shot| run.status().guides_shot(shot))
    );
}
fn cosmic(run: &mut Run, spot: Option<Spot>) {
    select(run, spot, Mission::CosmicPlague);
    run.hit(E::SpaceWarp);
    times(run, E::Spinner(12), 6);
    run.hit(E::Spinner(3));
    run.hit(E::SpaceWarp);
    completed(run, Mission::CosmicPlague, 1_750_000);
}
fn warp(run: &mut Run, spot: Option<Spot>, exit: Shot) {
    select(run, spot, Mission::TimeWarp);
    times(run, E::Slingshot, 24);
    run.hit(E::Shot(exit));
    assert_eq!(run.status().mission_stage, 0);
    assert_eq!(
        run.status().mission,
        MissionStatus::Active {
            mission: Mission::TimeWarp,
            remaining: 1
        }
    );
    run.hit(E::Slingshot);
    assert!(run.status().guides_shot(Shot::LaunchRamp));
    assert!(run.status().guides_shot(Shot::Hyperspace));
    assert!(!run.status().guides_shot(Shot::BlackHole));
    run.hit(E::Shot(exit));
    completed(run, Mission::TimeWarp, 2_000_000);
}

#[test]
fn promoted_player_can_reach_fleet_admiral_and_warp_back_one_rank() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    for rank in [Rank::Lieutenant, Rank::Captain] {
        secret(&mut run, None);
        secret(&mut run, None);
        assert_eq!(run.status().rank, rank);
    }
    for rank in [Rank::LieutenantCommander, Rank::Commander] {
        cosmic(&mut run, None);
        select(&mut run, Some(Spot::Top), Mission::StrayComet);
        bank(&mut run, B::RightHazard);
        run.hit(E::Shot(Shot::Hyperspace));
        completed(&run, Mission::StrayComet, 1_000_000);
        assert_eq!(run.status().rank, rank);
    }
    warp(&mut run, None, Shot::LaunchRamp);
    assert_eq!(run.status().rank, Rank::Commodore);
    assert_eq!(run.status().rank_cells, 12);
    warp(&mut run, None, Shot::Hyperspace);
    assert_eq!(run.status().rank, Rank::Commander);
    assert_eq!(run.status().rank_cells, 12);
    warp(&mut run, None, Shot::LaunchRamp);
    assert_eq!(run.status().rank, Rank::Admiral);
    assert_eq!(run.status().rank_cells, 0);
    select(&mut run, None, Mission::Maelstrom);
    bank(&mut run, B::Booster);
    bank(&mut run, B::Mission);
    times(&mut run, E::Lane(Lane::Out(Side::Left)), 5);
    let ramp = E::Shot(Shot::LaunchRamp);
    assert_eq!(run.status().goal(), Some(MissionGoal::Refuel));
    assert!(run.guides(ramp));
    let mut alternate = run;
    alternate.hit(E::Refuel(pinball_core::FuelRollover::Half));
    run.hit(ramp);
    for branch in [run, alternate] {
        assert_eq!(
            branch.status().goal(),
            Some(MissionGoal::Shot(Shot::LaunchRamp))
        );
        assert_eq!(branch.status().mission_stage, 4);
    }
    run.hit(E::Shot(Shot::LaunchRamp));
    assert_eq!(run.status().goal(), Some(MissionGoal::Spin));
    run.hit(E::Spinner(1));
    run.hit(E::Shot(Shot::GreenWormhole));
    run.hit(E::Shot(Shot::Hyperspace));
    completed(&run, Mission::Maelstrom, 5_000_000);
    assert_eq!(run.status().rank, Rank::FleetAdmiral);
    warp(&mut run, Some(Spot::Bottom), Shot::LaunchRamp);
    assert_eq!(run.status().rank, Rank::FleetAdmiral);
    warp(&mut run, Some(Spot::Bottom), Shot::Hyperspace);
    assert_eq!(run.status().rank, Rank::Admiral);
}

#[test]
fn remaining_missions_count_their_own_contacts_and_award_once() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Top), Mission::BugHunt);
    times(
        &mut run,
        E::Target(Target {
            bank: B::Mission,
            spot: Spot::Top,
        }),
        15,
    );
    completed(&run, Mission::BugHunt, 750_000);
    for _ in 0..4 {
        secret(&mut run, None);
    }
    assert_eq!(run.status().rank, Rank::Captain);

    select(&mut run, Some(Spot::Bottom), Mission::BlackHoleThreat);
    run.hit(E::Shot(Shot::BlackHole));
    clear_launch_lanes(&mut run);
    run.hit(E::Shot(Shot::BlackHole));
    completed(&run, Mission::BlackHoleThreat, 1_000_000);
    let before = run.status().score;
    run.hit(E::Shot(Shot::BlackHole));
    assert_eq!(run.status().score - before, 20_000);

    select(&mut run, Some(Spot::Middle), Mission::SpaceRadiation);
    bank(&mut run, B::RightHazard);
    assert_eq!(run.status().mission_stage, 0);
    bank(&mut run, B::LeftHazard);
    run.hit(E::Shot(Shot::GreenWormhole));
    completed(&run, Mission::SpaceRadiation, 1_000_000);
    cosmic(&mut run, None);
    cosmic(&mut run, None);
    cosmic(&mut run, None);
    assert_eq!(run.status().rank, Rank::Commander);

    select(&mut run, Some(Spot::Top), Mission::SatelliteRetrieval);
    times(&mut run, E::AttackBumper, 3);
    times(&mut run, E::SatelliteBumper, 3);
    completed(&run, Mission::SatelliteRetrieval, 1_250_000);

    select(&mut run, Some(Spot::Bottom), Mission::DoomsdayMachine);
    times(&mut run, E::Lane(Lane::Return(Side::Right)), 3);
    times(&mut run, E::Lane(Lane::Out(Side::Left)), 3);
    completed(&run, Mission::DoomsdayMachine, 1_250_000);
    assert_eq!(run.status().rank, Rank::Commodore);

    select(&mut run, Some(Spot::Middle), Mission::Recon);
    times(&mut run, E::Lane(Lane::Return(Side::Right)), 8);
    times(&mut run, E::Reentry(Spot::Top), 7);
    completed(&run, Mission::Recon, 1_250_000);
}

// Spend half the minute on each ball. The launcher must pause the feature
// while the ball waits there, even when the wait exceeds a full minute.
fn resume_one_tick_before_expiry(run: &mut Run) {
    let second = pinball_core::TICKS_PER_SECOND;
    for _ in 0..30 * second {
        run.tick();
    }
    let progress = run.status().mission;
    run.drain();
    for _ in 0..65 * second {
        run.tick();
    }
    assert_eq!(run.status().mission, progress);
    assert_eq!(run.status().mission_stage, 1);
    assert!(run.start_ball());
    run.hit(E::Refuel(pinball_core::FuelRollover::Full));
    for _ in 0..30 * second - 1 {
        run.tick();
    }
}

#[test]
fn timed_mission_setups_reset_if_their_feature_expires_before_fuel() {
    let mut ensign = Run::default();
    ensign.start_ball();
    cadet(&mut ensign);
    let mut captain = ensign;
    for _ in 0..4 {
        secret(&mut captain, None);
    }
    for (mut run, spot, mission, finish) in [
        (ensign, Spot::Bottom, Mission::AlienMenace, E::AttackBumper),
        (
            ensign,
            Spot::Middle,
            Mission::Rescue,
            E::Shot(Shot::Hyperspace),
        ),
        (
            captain,
            Spot::Bottom,
            Mission::BlackHoleThreat,
            E::Shot(Shot::BlackHole),
        ),
    ] {
        select(&mut run, Some(spot), mission);
        for lane in SLOTS {
            let setup = match mission {
                Mission::AlienMenace => E::Reentry(lane),
                Mission::Rescue => target(B::Booster, lane),
                _ => E::Lane(Lane::Launch(lane)),
            };
            run.hit(setup);
        }
        assert_eq!(run.status().mission_stage, 1);
        if mission == Mission::AlienMenace {
            times(&mut run, finish, 7);
        }
        resume_one_tick_before_expiry(&mut run);
        let mut before_expiry = run;
        before_expiry.hit(finish);
        let points = if mission == Mission::BlackHoleThreat {
            1_000_000
        } else {
            750_000
        };
        completed(&before_expiry, mission, points);

        run.tick();
        assert_eq!(run.status().mission_stage, 0);
        assert!(run.status().fuel_seconds > 0);
        run.hit(finish);
        assert_eq!(
            run.status().mission,
            MissionStatus::Active {
                mission,
                remaining: 3
            }
        );
    }
}

#[test]
fn rescue_guides_the_orbit_exit_by_the_standing_pink_targets() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Middle), Mission::Rescue);
    assert!(run.guides(E::Shot(Shot::Orbit)));
    assert_eq!(run.status().suggested_gate(), None);

    run.hit(target(B::Booster, Spot::Bottom));
    assert!(!run.guides(E::Shot(Shot::Orbit)));
    assert!(run.guides(target(B::Booster, Spot::Middle)));
    run.hit(target(B::Booster, Spot::Middle));
    assert!(run.guides(E::Shot(Shot::Orbit)));
    assert_eq!(
        run.status().suggested_gate(),
        Some(pinball_core::GateTarget::UpperLanes)
    );

    run.hit(target(B::Booster, Spot::Top));
    assert!(!run.guides(E::Shot(Shot::Orbit)));
    assert!(run.guides(E::Shot(Shot::Hyperspace)));
}

#[test]
fn rescue_keeps_the_partly_lowered_boosters_across_a_drain() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Middle), Mission::Rescue);
    let first = Target {
        bank: B::Booster,
        spot: Spot::Top,
    };
    run.hit(E::Target(first));
    run.drain();
    assert!(run.status().target_down(first));
    assert!(run.start_ball());
    run.hit(target(B::Booster, Spot::Middle));
    run.hit(target(B::Booster, Spot::Bottom));
    run.tick();
    assert_eq!(run.status().mission_stage, 1);
    assert!(run.status().guides_shot(Shot::Hyperspace));
    run.hit(E::Shot(Shot::Hyperspace));
    completed(&run, Mission::Rescue, 750_000);
}

#[test]
fn rescue_and_alien_menace_require_their_setup() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Middle), Mission::Rescue);
    run.hit(E::Shot(Shot::Hyperspace));
    assert_eq!(run.status().mission_stage, 0);
    bank(&mut run, B::Booster);
    run.hit(E::Shot(Shot::Hyperspace));
    completed(&run, Mission::Rescue, 750_000);
    select(&mut run, Some(Spot::Bottom), Mission::AlienMenace);
    times(&mut run, E::Reentry(Spot::Top), 3);
    assert_eq!(run.status().mission_stage, 0);
    for spot in [Spot::Middle, Spot::Bottom] {
        run.hit(E::Reentry(spot));
    }
    times(&mut run, E::AttackBumper, 8);
    completed(&run, Mission::AlienMenace, 750_000);
}

#[test]
fn steering_the_lamps_cannot_undo_three_distinct_mission_crossings() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Bottom), Mission::AlienMenace);
    for lane in SLOTS {
        // Move the same lamp under the next crossing every time.
        run.shift_lanes(Side::Right);
        assert_eq!(run.status().next_lane(), Some(lane));
        run.hit(E::Reentry(lane));
        run.tick();
    }
    assert_eq!(run.status().mission_stage, 1);
    assert_eq!(run.status().attack_level, 1);
    times(&mut run, E::AttackBumper, 8);
    completed(&run, Mission::AlienMenace, 750_000);
}

#[test]
fn a_missing_lane_stays_lit_across_balls_even_with_scrambled_lane_lamps() {
    let mut run = Run::default();
    run.start_ball();
    cadet(&mut run);
    select(&mut run, Some(Spot::Bottom), Mission::AlienMenace);
    run.hit(E::Reentry(Spot::Bottom));
    run.hit(E::Reentry(Spot::Top));
    run.shift_lanes(Side::Left);
    run.drain();
    assert_eq!(run.status().next_lane(), Some(Spot::Middle));
    assert!(run.status().guides_shot(Shot::Orbit));
    assert_eq!(
        run.status().suggested_gate(),
        Some(pinball_core::GateTarget::UpperLanes)
    );
    for lane in SLOTS {
        assert_eq!(run.guides(E::Reentry(lane)), lane == Spot::Middle);
    }
    run.start_ball();
    run.hit(E::Reentry(Spot::Top));
    assert_eq!(run.status().next_lane(), Some(Spot::Middle));
    run.hit(E::Reentry(Spot::Middle));
    run.tick();
    assert_eq!(run.status().next_lane(), None);
    assert_eq!(run.status().goal(), Some(MissionGoal::Bump));
    assert!(run.status().guides_shot(Shot::Orbit));
}
