//! Reproducible balance diagnostic. Use the same varied-height controller
//! across revisions. These outcomes describe the script, not human players.
//! Run with cargo run --release -p pinball-core --example openings
//! Add -- --routes for first-ball shot frequency and time on tracks.
#[path = "openings/routes.rs"]
mod routes;

use pinball_core::{Mission, MissionStatus, Side, TICKS_PER_SECOND, Table};

struct Player {
    height: u32,
    random: u32,
    release: Option<(Side, u32)>,
    next_press: u32,
    previous_y: f32,
}

impl Player {
    fn new(ms: u32, height: u32) -> Self {
        Self {
            height,
            random: 0x4a79_af30 + 5427 * ms + 3301 * height,
            release: None,
            next_press: 0,
            previous_y: 500.,
        }
    }

    fn react(&mut self, table: &mut Table, tick: u32) {
        if let Some((side, at)) = self.release
            && tick == at
        {
            table.set_flipper(side, false);
            self.release = None;
        }
        let (x, y) = table.position();
        let descending = y >= self.previous_y;
        self.previous_y = y;
        if descending
            && tick >= self.next_press
            && (50.0..250.0).contains(&x)
            && (self.height as f32..=455.).contains(&y)
            && table.active_shot().is_none()
        {
            let side = if x < 150. { Side::Left } else { Side::Right };
            table.set_flipper(side, true);
            self.release = Some((side, tick + 14));
            self.next_press = tick + 30;
            self.random = self
                .random
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            self.height = 395 + (self.random >> 24) % 45;
        }
    }
}

#[derive(Default)]
struct Results {
    starts: u32,
    advanced: u32,
    completed: u32,
    quick_drains: u32,
}

impl Results {
    fn play(&mut self, ms: u32, height: u32) {
        let mut player = Player::new(ms, height);
        let mut table = Table::default();
        table.launch(ms as f32 / 1000. / 0.85);
        let mut start = None;
        let mut advanced = false;
        for tick in 0..60 * TICKS_PER_SECOND {
            if tick % 2 == 0 {
                player.react(&mut table, tick);
            }
            table.tick();
            if !table.is_live() {
                if let Some((at, _)) = start
                    && tick - at <= 330
                {
                    self.quick_drains += 1;
                }
                return;
            }
            match table.status().mission {
                MissionStatus::Active {
                    mission: Mission::Science,
                    ..
                } => return,
                MissionStatus::Active { remaining, .. } => {
                    let (_, initial) = *start.get_or_insert_with(|| {
                        self.starts += 1;
                        (tick, remaining)
                    });
                    if !advanced && remaining < initial {
                        advanced = true;
                        self.advanced += 1;
                    }
                }
                MissionStatus::Complete { .. } => {
                    self.completed += 1;
                    return;
                }
                MissionStatus::Expired => return,
                _ => {}
            }
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--routes") {
        return routes::report();
    }
    let mut openings = 0;
    let mut results = Results::default();
    for height in (390..=440).step_by(5) {
        for ms in 0..=850 {
            results.play(ms, height);
            openings += 1;
        }
    }
    println!("{openings} openings, ordinary Cadet missions only, no nudges");
    println!("Starts     Advanced     Completed     Drained within 2.75 s");
    println!(
        "{:6} {:12} {:13} {:25}",
        results.starts, results.advanced, results.completed, results.quick_drains
    );
}
