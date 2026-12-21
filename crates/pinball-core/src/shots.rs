#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    LaunchRamp,
    Hyperspace,
    BlackHole,
    YellowWormhole,
    RedWormhole,
    GreenWormhole,
    GravityWell,
}

impl Shot {
    pub(crate) const WORMHOLES: [Self; 3] =
        [Self::YellowWormhole, Self::RedWormhole, Self::GreenWormhole];

    pub(crate) fn is_wormhole(self) -> bool {
        Self::WORMHOLES.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::LaunchRamp => "Launch ramp",
            Self::Hyperspace => "Hyperspace",
            Self::BlackHole => "Black hole",
            Self::YellowWormhole => "Yellow wormhole",
            Self::RedWormhole => "Red wormhole",
            Self::GreenWormhole => "Green wormhole",
            Self::GravityWell => "Gravity Well",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShotPath {
    pub shot: Shot,
    pub mouth: (f32, f32),
    pub radius: f32,
    pub deck: &'static [(f32, f32)],
    pub exit: (f32, f32),
    velocity: (f32, f32),
    hold: f32,
}

pub(crate) const GRAVITY_WELL_MOUTH: (f32, f32) = (154.0, 340.0);

pub const SHOT_PATHS: [ShotPath; 7] = [
    ShotPath {
        shot: Shot::LaunchRamp,
        mouth: (146.0, 285.0),
        radius: 15.0,
        deck: &[
            (128.0, 222.0),
            (149.0, 157.0),
            (192.0, 111.0),
            (231.0, 129.0),
            (251.0, 187.0),
        ],
        exit: (251.0, 187.0),
        velocity: (-52.0, 190.0),
        hold: 0.0,
    },
    ShotPath {
        shot: Shot::Hyperspace,
        mouth: (202.0, 312.0),
        radius: 15.0,
        deck: &[
            (203.0, 241.0),
            (180.0, 188.0),
            (132.0, 157.0),
            (74.0, 171.0),
            (45.0, 234.0),
        ],
        exit: (45.0, 234.0),
        velocity: (65.0, 185.0),
        hold: 0.0,
    },
    ShotPath {
        shot: Shot::BlackHole,
        mouth: (59.0, 151.0),
        radius: 12.0,
        deck: &[],
        exit: (66.0, 173.0),
        velocity: (215.0, 112.0),
        hold: 0.32,
    },
    ShotPath {
        shot: Shot::YellowWormhole,
        mouth: (111.0, 294.0),
        radius: 11.0,
        deck: &[],
        exit: (217.0, 277.0),
        velocity: (-108.0, 190.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::RedWormhole,
        mouth: (239.0, 256.0),
        radius: 11.0,
        deck: &[],
        exit: (128.0, 314.0),
        velocity: (112.0, 160.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GreenWormhole,
        mouth: (45.0, 278.0),
        radius: 11.0,
        deck: &[],
        exit: (88.0, 307.0),
        velocity: (120.0, 138.0),
        hold: 0.21,
    },
    ShotPath {
        shot: Shot::GravityWell,
        mouth: GRAVITY_WELL_MOUTH,
        radius: 13.0,
        deck: &[],
        exit: (155.0, 315.0),
        velocity: (150.0, -480.0),
        hold: 0.32,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transit {
    index: usize,
    exit_index: usize,
    waypoint: usize,
    wait: f32,
}

impl Transit {
    pub(crate) fn enter(position: (f32, f32), dy: f32, gravity_well: bool) -> Option<Self> {
        SHOT_PATHS
            .iter()
            .position(|path| {
                (path.shot != Shot::GravityWell || gravity_well)
                    && (path.deck.is_empty() || dy < -70.0)
                    && (position.0 - path.mouth.0).powi(2) + (position.1 - path.mouth.1).powi(2)
                        <= path.radius.powi(2)
            })
            .map(|index| Self {
                index,
                exit_index: index,
                waypoint: 0,
                wait: SHOT_PATHS[index].hold,
            })
    }

    pub(crate) fn path(self) -> &'static ShotPath {
        &SHOT_PATHS[self.index]
    }

    pub(crate) fn redirect_to(&mut self, destination: Shot) {
        self.exit_index = SHOT_PATHS
            .iter()
            .position(|path| path.shot == destination)
            .expect("wormhole destination must have a shot path");
    }

    pub(crate) fn step(&mut self, position: &mut (f32, f32), seconds: f32) -> Option<(f32, f32)> {
        let path = self.path();
        if let Some(&(x, y)) = path.deck.get(self.waypoint) {
            let (dx, dy) = (x - position.0, y - position.1);
            let distance = crate::distance(dx, dy);
            let travel = 480.0 * seconds;
            if distance <= travel {
                *position = (x, y);
                self.waypoint += 1;
            } else {
                position.0 += dx * (travel / distance);
                position.1 += dy * (travel / distance);
            }
        } else if self.wait > 0.0 {
            self.wait -= seconds;
        } else {
            let exit = &SHOT_PATHS[self.exit_index];
            *position = exit.exit;
            return Some(exit.velocity);
        }
        None
    }
}
