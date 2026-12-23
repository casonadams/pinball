//! Reproducible balance diagnostic. Use the same varied-height controller
//! across revisions. These outcomes describe the script, not human players.
//! Run with cargo run --release -p pinball-core --example openings
//! Add -- --plunges to sweep the shooter lane and all skill returns.
//! Add -- --routes for first-ball shot frequency and time on tracks.
//! Add -- --steady to look for loops when flipping at the same height.
//! Add -- --full for the same hands starting with a full, unaimed plunge.
//! Add -- --aimed to vary the timing of every shot in the starter missions.
#[path = "openings/aimed.rs"]
mod aimed;
#[path = "openings/balance.rs"]
mod balance;
#[path = "openings/plunges.rs"]
mod plunges;
#[path = "openings/routes.rs"]
mod routes;

use pinball_core::{CENTER_X, HEIGHT, Mission, MissionStatus, Side, TICKS_PER_SECOND, Table};

struct Player {
    pivot: f32,
    threshold: f32,
    random: Option<u32>,
    release: Option<(Side, u32)>,
    next_press: u32,
    previous_y: f32,
}

impl Player {
    fn new(ms: u32, height: u32) -> Self {
        // Keep the original seeds and offsets (-40 to +10) even if the
        // playfield is resized. The old pivot was at y = 430.
        let pivot = Table::default().flippers()[0].pivot.1;
        Self {
            pivot,
            threshold: pivot + height as f32 - 430.,
            random: Some(0x4a79_af30 + 5427 * ms + 3301 * height),
            release: None,
            next_press: 0,
            previous_y: HEIGHT,
        }
    }

    fn react(&mut self, table: &mut Table, tick: u32) -> bool {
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
            && (CENTER_X - 100.0..CENTER_X + 100.0).contains(&x)
            && (self.threshold..=self.pivot + 25.).contains(&y)
            && table.active_shot().is_none()
        {
            let side = if x < CENTER_X {
                Side::Left
            } else {
                Side::Right
            };
            table.set_flipper(side, true);
            self.release = Some((side, tick + 14));
            self.next_press = tick + 30;
            if let Some(seed) = &mut self.random {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                self.threshold = self.pivot - 35. + ((*seed >> 24) % 45) as f32;
            }
            return true;
        }
        false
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
    match std::env::args().nth(1).as_deref() {
        Some("--plunges") => return plunges::report(),
        Some("--routes") => return routes::varied(false),
        Some("--steady") => return routes::steady(),
        Some("--full") => return routes::varied(true),
        Some("--aimed") => return aimed::report(),
        _ => {}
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
