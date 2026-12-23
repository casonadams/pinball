use crate::{FuelRollover, Lane, REENTRY_HALF_WIDTH, REENTRY_LANES, Side, Spot, TableEvent};

#[derive(Clone, Copy, Debug)]
pub struct Sensor {
    pub center: (f32, f32),
    pub half_width: f32,
    pub event: TableEvent,
}

pub const SENSORS: &[Sensor] = &[
    gate(
        REENTRY_LANES[0],
        REENTRY_HALF_WIDTH,
        TableEvent::Reentry(Spot::Top),
    ),
    gate(
        REENTRY_LANES[1],
        REENTRY_HALF_WIDTH,
        TableEvent::Reentry(Spot::Middle),
    ),
    gate(
        REENTRY_LANES[2],
        REENTRY_HALF_WIDTH,
        TableEvent::Reentry(Spot::Bottom),
    ),
    gate(
        (215.0, 207.0),
        11.0,
        TableEvent::Lane(Lane::Launch(Spot::Top)),
    ),
    gate(
        (242.0, 207.0),
        11.0,
        TableEvent::Lane(Lane::Launch(Spot::Middle)),
    ),
    gate(
        (269.0, 207.0),
        11.0,
        TableEvent::Lane(Lane::Launch(Spot::Bottom)),
    ),
    gate(
        (51.0, 452.0),
        12.0,
        TableEvent::Lane(Lane::Return(Side::Left)),
    ),
    gate(
        (333.0, 452.0),
        12.0,
        TableEvent::Lane(Lane::Return(Side::Right)),
    ),
    gate((13.0, 507.0), 12.0, TableEvent::Lane(Lane::Out(Side::Left))),
    gate(
        (371.0, 507.0),
        12.0,
        TableEvent::Lane(Lane::Out(Side::Right)),
    ),
    gate((151.0, 356.0), 12.0, TableEvent::Lane(Lane::Bonus)),
    // Keep Space Warp in the open just left of the center ramp.
    gate((147.0, 260.0), 14.0, TableEvent::SpaceWarp),
    // A continuous row below the mission bank. Each half-width meets
    // the next at the midpoint, so one pass trips the nearest switch.
    fuel_gate(53.0, FuelRollover::Full),
    fuel_gate(65.0, FuelRollover::FiveSixths),
    fuel_gate(77.0, FuelRollover::TwoThirds),
    fuel_gate(89.0, FuelRollover::Half),
    fuel_gate(101.0, FuelRollover::OneThird),
    fuel_gate(113.0, FuelRollover::OneSixth),
    gate((269.0, 330.0), 13.0, TableEvent::Spinner(1)),
    gate((110.0, 289.0), 12.0, TableEvent::Spinner(1)),
];

const fn fuel_gate(x: f32, level: FuelRollover) -> Sensor {
    gate((x, 254.0), 6.0, TableEvent::Refuel(level))
}

const fn gate(center: (f32, f32), half_width: f32, event: TableEvent) -> Sensor {
    Sensor {
        center,
        half_width,
        event,
    }
}

impl Sensor {
    fn crosses(&self, from: f32, to: f32) -> bool {
        let y = self.center.1;
        if from < y {
            return to >= y;
        }
        from > y
            && to <= y
            && matches!(
                self.event,
                TableEvent::Spinner(_)
                    | TableEvent::Refuel(_)
                    | TableEvent::Lane(Lane::Launch(_))
                    | TableEvent::SpaceWarp
            )
    }
}

pub(crate) fn crossed(from: (f32, f32), to: (f32, f32), velocity: f32) -> Option<TableEvent> {
    SENSORS.iter().find_map(|sensor| {
        if !sensor.crosses(from.1, to.1) {
            return None;
        }
        let (sx, sy) = sensor.center;
        // Test where the center crosses the switch. On a diagonal the
        // end of the substep may already be over the next lane.
        let x = from.0 + (to.0 - from.0) * ((sy - from.1) / (to.1 - from.1));
        ((sx - x).abs() <= sensor.half_width).then(|| match sensor.event {
            TableEvent::Spinner(_) => {
                TableEvent::Spinner((velocity.abs() / 80.0).clamp(1.0, 12.0) as u8)
            }
            event => event,
        })
    })
}
