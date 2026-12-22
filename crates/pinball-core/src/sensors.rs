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
        (205.0, 200.0),
        9.0,
        TableEvent::Lane(Lane::Launch(Spot::Top)),
    ),
    gate(
        (227.0, 200.0),
        9.0,
        TableEvent::Lane(Lane::Launch(Spot::Middle)),
    ),
    gate(
        (249.0, 200.0),
        9.0,
        TableEvent::Lane(Lane::Launch(Spot::Bottom)),
    ),
    gate(
        (60.0, 388.0),
        12.0,
        TableEvent::Lane(Lane::Return(Side::Left)),
    ),
    gate(
        (224.0, 388.0),
        12.0,
        TableEvent::Lane(Lane::Return(Side::Right)),
    ),
    gate((15.0, 417.0), 12.0, TableEvent::Lane(Lane::Out(Side::Left))),
    gate(
        (261.0, 417.0),
        12.0,
        TableEvent::Lane(Lane::Out(Side::Right)),
    ),
    gate((127.0, 335.0), 12.0, TableEvent::Lane(Lane::Bonus)),
    gate((115.0, 142.0), 11.0, TableEvent::SpaceWarp),
    // Keep the whole strip below the mission bank and left of the destinations.
    fuel_gate(53.0, FuelRollover::Full),
    fuel_gate(65.0, FuelRollover::FiveSixths),
    fuel_gate(77.0, FuelRollover::TwoThirds),
    fuel_gate(89.0, FuelRollover::Half),
    fuel_gate(101.0, FuelRollover::OneThird),
    fuel_gate(113.0, FuelRollover::OneSixth),
    gate((193.0, 341.0), 13.0, TableEvent::Spinner(1)),
    gate((62.0, 214.0), 12.0, TableEvent::Spinner(1)),
];

const fn fuel_gate(x: f32, level: FuelRollover) -> Sensor {
    gate((x, 264.0), 5.0, TableEvent::Refuel(level))
}

const fn gate(center: (f32, f32), half_width: f32, event: TableEvent) -> Sensor {
    Sensor {
        center,
        half_width,
        event,
    }
}

pub(crate) fn crossed((x, from_y, to_y): (f32, f32, f32), velocity: f32) -> Option<TableEvent> {
    SENSORS.iter().find_map(|sensor| {
        let (sx, sy) = sensor.center;
        let flag = matches!(sensor.event, TableEvent::Spinner(_));
        let down = from_y < sy && to_y >= sy;
        let up = flag && from_y > sy && to_y <= sy;
        ((down || up) && (sx - x).abs() <= sensor.half_width).then(|| match sensor.event {
            TableEvent::Spinner(_) => {
                TableEvent::Spinner((velocity.abs() / 80.0).clamp(1.0, 12.0) as u8)
            }
            event => event,
        })
    })
}
