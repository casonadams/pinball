//! A catch gives the player time to look up the table. Preview the first
//! contact from that catch, then clear the line as the ball starts to roll.
use std::rc::Rc;

use nsh_core::prelude::*;
use pinball_core::{FLIPPER_RADIUS, Flipper, Side, TICKS_PER_SECOND, Table, TableEvent};

use super::ink::{Ink, Pos, screen};
use crate::{guidance::Aim, play::Play};

const GOLD: u32 = 0xffda72;
const NAVY: u32 = 0x06142a;

#[derive(PartialEq)]
pub(super) struct Preview {
    side: Side,
    mark: &'static str,
    fraction: f32,
    path: Vec<Pos>,
}

pub(super) fn preview(play: Play) -> Memo<Option<Rc<Preview>>> {
    // A held catch can last seconds. Recalculate only when the side or
    // recommendation changes, never on each paint or each tick of fuel.
    let choice = computed(move || play.motion.get().aiming);
    computed(move || {
        let (side, aim) = choice.get()?;
        let table = play.table.get_untracked();
        if play.motion.get_untracked().cradle(table) != Some(side) {
            return None;
        }
        Preview::project(table, side, aim).map(Rc::new)
    })
}

impl Preview {
    fn project(mut sample: Table, side: Side, aim: Aim) -> Option<Self> {
        let raised = sample.flippers()[side as usize];
        sample.set_flipper(side, false);
        for _ in 0..aim.roll {
            sample.tick();
        }
        let bat = sample.flippers()[side as usize];
        let (x, y) = sample.position();
        let (u, v) = (bat.tip.0 - bat.pivot.0, bat.tip.1 - bat.pivot.1);
        let fraction =
            (((x - bat.pivot.0) * u + (y - bat.pivot.1) * v) / (u * u + v * v)).clamp(0., 1.);
        // The player is still holding the arm up. Start the dots where
        // the projected shot clears its upper edge.
        let edge = raised.pivot.1 + (raised.tip.1 - raised.pivot.1) * fraction - FLIPPER_RADIUS;
        let mut path = Vec::new();
        sample.set_flipper(side, true);
        for _ in 0..2 * TICKS_PER_SECOND {
            // A crossing can immediately complete a stage. Use the objective
            // before the crossing to decide where this preview should end.
            let before = sample;
            let hit = sample.tick();
            if !sample.is_live() {
                return None;
            }
            if !path.is_empty() || sample.position().1 < edge {
                path.push(screen(sample.position()));
            }
            if sample.active_shot().is_some()
                || hit.is_some_and(|event| {
                    !matches!(
                        event,
                        TableEvent::Spinner(_) | TableEvent::SpaceWarp | TableEvent::Lane(_)
                    ) || before.guides(event)
                })
            {
                return Some(Self {
                    side,
                    mark: aim.mark,
                    fraction,
                    path,
                });
            }
        }
        None
    }

    pub fn draw(&self, ink: &mut Ink) {
        // Stop short of the target so its opening and number stay clear.
        let mut points = self.path.iter().rev().copied();
        let Some(end) = points.next() else {
            return;
        };
        let Some(head) = points.find(|p| (p.0 - end.0).hypot(p.1 - end.1) > 21.) else {
            return;
        };
        ink.add(|p| {
            let p = p.save().begin_path().move_to(head.0, head.1);
            points
                .fold(p, |p, point| p.line_to(point.0, point.1))
                .line_dash(&[px(2.), px(7.)])
                .stroke_color(rgba(0x030b21cb))
                .line_width(4.5)
                .stroke()
                .stroke_color(rgba(0xffde80ee))
                .line_width(2.25)
                .stroke()
                .restore()
        });
        let angle = (end.0 - head.0).atan2(head.1 - end.1);
        ink.local(head, angle);
        let chevron = [(-5.5, 4.), (0., -1.), (5.5, 4.)];
        ink.line(&chevron, (5., rgb(NAVY)));
        ink.line(&chevron, (2.6, rgb(GOLD)));
        ink.restore();
        self.label(ink);
    }

    fn label(&self, ink: &mut Ink) {
        let x = if self.side == Side::Left { 103. } else { 281. };
        let y = 471.;
        ink.line(&[(x - 31., y), (x + 31., y)], (22., rgb(0x865f31)));
        ink.line(&[(x - 31., y), (x + 31., y)], (20., rgb(NAVY)));
        ink.word((self.mark, (x, y + 4.4)), (13, GOLD));
    }

    pub fn insert(&self, ink: &mut Ink, bats: [Flipper; 2]) {
        let bat = bats[self.side as usize];
        let (x, y) = screen(bat.pivot);
        let (tx, ty) = screen(bat.tip);
        let mark = (x + (tx - x) * self.fraction, y + (ty - y) * self.fraction);
        ink.glow((mark, 13.), 0xffda7280);
        ink.ring((mark, 5.7), (3.5, rgb(NAVY)));
        ink.ring((mark, 5.7), (1.9, rgb(GOLD)));
    }
}
