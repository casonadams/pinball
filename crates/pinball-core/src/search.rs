use crate::{Ball, Route, STEP, TICKS_PER_SECOND, distance, shots};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Search {
    anchor: (f32, f32),
    ticks: u32,
}

impl Search {
    fn confined(&mut self, position: (f32, f32), (radius, seconds): (f32, u32)) -> bool {
        let (x, y) = self.anchor;
        if (position.0 - x).powi(2) + (position.1 - y).powi(2) > radius * radius {
            self.anchor = position;
            self.ticks = 0;
        }
        self.ticks += 1;
        self.ticks >= seconds * TICKS_PER_SECOND
    }
}

impl Ball {
    pub(super) fn recover_if_stuck(&mut self) {
        // Keep a deliberate flipper cradle and a timed scoop indefinitely.
        if self.route != Route::Free || self.y >= crate::flippers::REACH {
            self.rest = Search::default();
            self.region = Search::default();
            return;
        }
        let position = (self.x, self.y);
        if self.rest.confined(position, (2.0, 3)) || self.region.confined(position, (54.0, 10)) {
            self.route = Route::Recall;
            self.contacts = 0;
        }
    }

    // Lift the ball clear of the switches and place it back on the return
    // track. A repeated kick can otherwise trap it in a scoring cycle.
    pub(super) fn recall(&mut self) {
        let (x, y) = shots::RETURN;
        let remaining = distance(x - self.x, y - self.y);
        let travel = 560.0 * STEP;
        if remaining <= travel {
            (self.x, self.y) = shots::RETURN;
            (self.dx, self.dy) = shots::RETURN_VELOCITY;
            self.route = Route::Free;
        } else {
            self.x += (x - self.x) * (travel / remaining);
            self.y += (y - self.y) * (travel / remaining);
        }
    }
}
