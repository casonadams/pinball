//! The center of the apron is visible from both flippers. Keep the goal
//! here even during a gate decision or a score burst.
use nsh_core::prelude::*;
use pinball_core::{
    BallStatus, CENTER_X, MissionGoal as Goal, MissionStatus, Shot, Status, TargetBank,
};

use super::ink::{Ink, linear};
use crate::theme::{CYAN, ICE};

const GOLD: u32 = 0xffda72;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Display {
    command: &'static str,
    progress: Option<(u8, u8)>,
    color: u32,
}

impl Display {
    pub fn new(s: Status) -> Self {
        let mut display = Self {
            command: "Hit orange targets",
            progress: None,
            color: GOLD,
        };
        if s.ball == BallStatus::GameOver {
            display.command = "Game over";
        } else if s.tilt_active() {
            display.command = "TILT";
            display.color = 0xff7388;
        } else if matches!(s.mission, MissionStatus::Expired)
            || (matches!(s.mission, MissionStatus::Ready(_)) && s.out_of_fuel())
        {
            display.command = "Blue ramp for fuel";
            display.color = 0x73ffb0;
        } else {
            match s.mission {
                MissionStatus::Ready(_) => display.command = "Shoot blue ramp",
                MissionStatus::Active { mission, remaining } => {
                    let total = mission.stage_total(s.mission_stage);
                    display.command = command(s.goal().expect("active mission has a goal"));
                    if total > 1 {
                        display.progress = Some((total.saturating_sub(remaining), total));
                    }
                }
                MissionStatus::Complete { .. } => {
                    display.command = "Hit orange again";
                    display.color = CYAN;
                }
                _ => {}
            }
        }
        display
    }

    pub fn draw(self, ink: &mut Ink) {
        ink.local((CENTER_X, 570.), 0.);
        let rim = [
            (-117., -14.),
            (117., -14.),
            (124., -7.),
            (124., 7.),
            (117., 14.),
            (-117., 14.),
            (-124., 7.),
            (-124., -7.),
            (-117., -14.),
        ];
        ink.line(&rim, (4., rgb(0x040d1f)));
        ink.shape(
            &rim,
            linear((0., -14.), (0., 14.), &[0x172e4b, 0x07152c, 0x060f21]),
        );
        ink.line(&rim, (1., rgba((self.color << 8) | 0xa4)));
        let c = (-105., 0.);
        ink.glow((c, 15.), (self.color << 8) | 0x4d);
        ink.ring((c, 6.), (1.6, rgb(self.color)));
        ink.disc((c, 2.2), rgb(self.color));
        for sign in [-1., 1.] {
            ink.line(
                &[(c.0 + sign * 5., 0.), (c.0 + sign * 9., 0.)],
                (1.55, rgb(self.color)),
            );
            ink.line(
                &[(c.0, sign * 5.), (c.0, sign * 9.)],
                (1.55, rgb(self.color)),
            );
        }
        if let Some((done, total)) = self.progress {
            ink.word((self.command, (-16., 4.7)), (16, ICE));
            ink.line(&[(64., -7.), (64., 7.)], (1., rgb(0x416080)));
            ink.word((&format!("{done}/{total}"), (93., 5.)), (16, self.color));
            let end = -89. + 144. * f32::from(done) / f32::from(total);
            ink.line(&[(-89., 9.5), (55., 9.5)], (3., rgb(0x294465)));
            if done > 0 {
                ink.line(&[(-89., 9.5), (end, 9.5)], (3., rgb(self.color)));
            }
        } else {
            ink.word((self.command, (9., 5.7)), (18, self.color));
        }
        ink.restore();
    }
}

fn shot_command(shot: Shot) -> &'static str {
    match shot {
        Shot::LaunchRamp => "Clear blue ramp",
        Shot::YellowWormhole => "Shoot pocket 1",
        Shot::RedWormhole => "Shoot pocket 2",
        Shot::GreenWormhole => "Shoot pocket 3",
        Shot::Hyperspace => "Shoot Hyper",
        Shot::BlackHole => "Shoot black hole",
        _ => shot.name(),
    }
}

fn command(goal: Goal) -> &'static str {
    match goal {
        Goal::Shot(shot) => shot_command(shot),
        Goal::Bank(bank) => match bank {
            TargetBank::Booster => "Hit pink targets",
            TargetBank::LeftHazard => "Left red bank",
            TargetBank::RightHazard => "Right red bank",
            _ => "Hit lit targets",
        },
        Goal::Bump => "Orbit to bumpers",
        Goal::Satellite => "Lone bumper",
        Goal::Rebound => "Hit slingshots",
        Goal::Reentry => "Orbit to lanes",
        Goal::ReentryBank => "Cross top lanes",
        Goal::LaunchBank => "Launch lanes",
        Goal::Outlane => "Cross outlanes",
        Goal::AnyLane => "Cross lanes",
        Goal::Drop => "Drop targets",
        Goal::Target => "Hit targets",
        Goal::Spot => "Hit spot targets",
        Goal::Wormhole => "Shoot any pocket",
        Goal::Spin => "Spin the flags",
        Goal::SpaceWarp => "Cross Space Warp",
        Goal::Warp => "Ramp or Hyper",
        Goal::Refuel => "Blue ramp for fuel",
    }
}
