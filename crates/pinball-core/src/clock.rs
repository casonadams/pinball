use std::time::Duration;

use crate::TICKS_PER_SECOND;

#[derive(Debug, Default)]
pub struct FrameClock {
    fractional: u64,
}

impl FrameClock {
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        const NANOS_PER_SECOND: u64 = 1_000_000_000;
        const MAX_FRAME: Duration = Duration::from_millis(50);
        let nanos = elapsed.min(MAX_FRAME).as_nanos() as u64;
        let scaled = self.fractional + nanos * u64::from(TICKS_PER_SECOND);
        self.fractional = scaled % NANOS_PER_SECOND;
        (scaled / NANOS_PER_SECOND) as u32
    }
}
