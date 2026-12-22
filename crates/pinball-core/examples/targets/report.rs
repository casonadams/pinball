use super::{Attempt, Play};
use pinball_core::{
    CENTER_X, FIXTURES, Lane, SENSORS, SHOT_PATHS, Shot, Side, Spot, TableEvent, Target, TargetBank,
};

type Pos = (f32, f32);

pub(super) struct Contact {
    event: TableEvent,
    at: Pos,
}

impl Contact {
    pub fn new(event: TableEvent, at: Pos) -> Self {
        let event = match event {
            TableEvent::Spinner(_) => TableEvent::Spinner(1),
            event => event,
        };
        Self { event, at }
    }

    fn distance(&self, pos: Pos) -> f32 {
        (self.at.0 - pos.0).hypot(self.at.1 - pos.1)
    }

    fn name(&self) -> String {
        let side = if self.at.0 < CENTER_X {
            "Left"
        } else {
            "Right"
        };
        match self.event {
            TableEvent::Shot(Shot::LaunchRamp) => "Launch ramp and fuel spinner".into(),
            TableEvent::Shot(s) => s.name().to_owned(),
            TableEvent::Target(t) => plate(t),
            TableEvent::AttackBumper => format!("Attack bumper at x={}", self.at.0),
            TableEvent::SatelliteBumper => "Satellite bumper".into(),
            TableEvent::LaunchBumper => "Launch bumper".into(),
            TableEvent::Slingshot => format!("{side} slingshot"),
            TableEvent::Spinner(_) => format!("{side} flag"),
            TableEvent::SpaceWarp => "Space Warp".into(),
            TableEvent::Refuel(n) => format!("Fuel strip {}/6", n as u8),
            TableEvent::Reentry(spot) => format!("Upper lane, {}", across(spot)),
            TableEvent::Lane(Lane::Launch(spot)) => format!("Launch lane, {}", across(spot)),
            TableEvent::Lane(Lane::Return(arm)) => format!("{arm:?} inlane"),
            TableEvent::Lane(Lane::Out(arm)) => format!("{arm:?} outlane"),
            TableEvent::Lane(Lane::Bonus) => "Bonus lane".into(),
            TableEvent::SkillShot(_) => unreachable!("launcher switches precede the catch"),
        }
    }
}

fn across(spot: Spot) -> &'static str {
    match spot {
        Spot::Top => "left",
        Spot::Middle => "center",
        Spot::Bottom => "right",
    }
}

fn plate(Target { bank, spot }: Target) -> String {
    let name = match bank {
        TargetBank::RightHazard => "Right hazards",
        TargetBank::LeftHazard => "Left hazards",
        TargetBank::Mission => "Mission",
        TargetBank::Booster => "Booster",
        TargetBank::Destination => "Destination",
        TargetBank::Fuel | TargetBank::Medal | TargetBank::Multiplier => {
            return format!("{bank:?}, {}", across(spot));
        }
    };
    format!("{name}, {spot:?}")
}

#[derive(Default)]
struct Windows {
    direct: Vec<u32>,
    follow: Vec<u32>,
    exits: [Vec<u32>; 4],
}

impl Windows {
    fn reachable(&self) -> bool {
        !self.direct.is_empty()
            || !self.follow.is_empty()
            || self.exits.iter().any(|w| !w.is_empty())
    }

    fn add(&mut self, attempt: Attempt, later: bool) {
        let roll = attempt.roll;
        if self.direct.last() == Some(&roll) || self.follow.last() == Some(&roll) {
            return;
        }
        let list = match attempt.play {
            Play::Hold if !later => &mut self.direct,
            Play::Hold => &mut self.follow,
            play => &mut self.exits[play as usize - 1],
        };
        if list.last() != Some(&roll) {
            list.push(roll);
        }
    }

    fn secondary(&self) -> String {
        let mut routes = vec![];
        if !self.follow.is_empty() {
            routes.push(ranges(&self.follow));
        }
        for (name, window) in ["tap", "left", "right", "both"]
            .into_iter()
            .zip(&self.exits)
        {
            if !window.is_empty() {
                routes.push(format!("{name} {}", ranges(window)));
            }
        }
        routes.join(" / ")
    }
}

fn ranges(ticks: &[u32]) -> String {
    ticks
        .chunk_by(|a, b| *b == *a + 1)
        .map(|chunk| match chunk {
            [n] => n.to_string(),
            [first, .., last] => format!("{first}–{last}"),
            [] => unreachable!(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) struct Report(Vec<(Contact, [Windows; 2])>);

impl Report {
    pub fn new() -> Self {
        let shots = SHOT_PATHS
            .iter()
            .map(|p| Contact::new(TableEvent::Shot(p.shot), p.mouth));
        let bed = FIXTURES
            .iter()
            .filter_map(|f| Some(Contact::new(f.kind.event()?, f.start)));
        let sensors = SENSORS.iter().map(|s| Contact::new(s.event, s.center));
        Self(
            shots
                .chain(bed)
                .chain(sensors)
                .map(|c| (c, Default::default()))
                .collect(),
        )
    }

    pub fn record(&mut self, attempt: Attempt, (hit, later): (Contact, bool)) {
        // The three attack bumpers, two slings and two flags share events.
        // Disambiguate using the ball's position on the contact tick.
        let Some((_, sides)) = self
            .0
            .iter_mut()
            .filter(|(c, _)| c.event == hit.event)
            .min_by(|(a, _), (b, _)| a.distance(hit.at).total_cmp(&b.distance(hit.at)))
        else {
            return;
        };
        sides[attempt.side as usize].add(attempt, later);
    }

    pub fn check(&self) -> Result<(), String> {
        let missing = self
            .0
            .iter()
            .filter(|(_, sides)| !sides.iter().any(Windows::reachable))
            .map(|(contact, _)| contact.name())
            .collect::<Vec<_>>();
        if missing.is_empty() {
            println!(
                "Reached all {} playfield contacts from settled catches",
                self.0.len()
            );
            Ok(())
        } else {
            Err(format!("No flipper route found for {}", missing.join(", ")))
        }
    }

    pub fn print(&self) {
        let mut reachable = 0;
        let mut direct = 0;
        println!("| Contact | Left direct | Right direct | Left follow-up | Right follow-up |");
        println!("| --- | --- | --- | --- | --- |");
        for (contact, sides) in &self.0 {
            reachable += usize::from(sides.iter().any(Windows::reachable));
            direct += usize::from(sides.iter().any(|w| !w.direct.is_empty()));
            let l = &sides[Side::Left as usize];
            let r = &sides[Side::Right as usize];
            println!(
                "| {} | {} | {} | {} | {} |",
                contact.name(),
                ranges(&l.direct),
                ranges(&r.direct),
                l.secondary(),
                r.secondary()
            );
        }
        eprintln!(
            "{reachable}/{} contacts reached, {direct} on a direct shot",
            self.0.len()
        );
    }
}
