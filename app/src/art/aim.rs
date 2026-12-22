//! A read-only shot map in the guide. The sample ball follows the same
//! table and controls as the live game. Only the initial inputs are saved.
use nsh_core::prelude::*;
use pinball_core::{
    Side::{self, Left, Right},
    TICKS_PER_SECOND, Table,
};

use super::{
    Icon, Lights, cabinet, fixtures, icon,
    ink::{Ink, Pos, elevated, screen},
    inserts, layer, live, rails, stage,
};
use crate::{feedback::Motion, theme::*};

mod shots;
use shots::{Example, LEFT, RIGHT};

#[derive(Clone, Copy, PartialEq)]
struct Selection {
    side: Side,
    index: usize,
}

impl Selection {
    fn shots(self) -> &'static [Example] {
        if self.side == Right { RIGHT } else { LEFT }
    }

    fn initial(side: Side, refill: bool) -> Self {
        let mut choice = Self { side, index: 0 };
        choice.index = choice
            .shots()
            .iter()
            .position(|s| {
                if refill {
                    s.aims_at_spinner()
                } else {
                    s.aims_at_bumpers()
                }
            })
            .unwrap_or(0);
        choice
    }

    fn example(self) -> Example {
        self.shots()[self.index]
    }

    fn setup(self) -> Table {
        let mut table = Table::default();
        table.launch(if self.side == Right { 0. } else { 0.442 / 0.85 });
        table.set_flipper(self.side, true);
        for _ in 0..5 * TICKS_PER_SECOND {
            table.tick();
        }
        table.set_flipper(self.side, false);
        for _ in 0..self.example().roll {
            table.tick();
        }
        table
    }

    fn trace(self, mut table: Table) -> Vec<Pos> {
        let mut points = vec![elevated(table.position(), 0.)];
        table.set_flipper(self.side, true);
        let example = self.example();
        for tick in 0..2 * TICKS_PER_SECOND {
            example.operate(&mut table, tick);
            let event = table.tick();
            if !table.is_live() {
                break;
            }
            points.push(elevated(table.position(), table.elevation()));
            if table.rolling_back() || event.is_some_and(|hit| example.reached(hit)) {
                break;
            }
        }
        points
    }
}

fn draw(ink: &mut Ink, example: Selection, ball: Table) {
    let path = example.trace(ball);
    let lights = Lights {
        mission: None,
        ..Lights::from_table(Table::default())
    };
    cabinet::draw(ink);
    rails::tracks(ink);
    fixtures::draw(ink, lights);
    rails::draw(ink, lights);
    inserts::instruments(ink, lights);
    ink.line(&path, (8., rgba(0x020920c0)));
    ink.line(&path, (4., rgb(0xffc461)));
    ink.line(&path, (1.5, rgb(0xfff5d4)));
    ink.ring((path[0], 11.), (2., rgb(CYAN)));
    live::draw(ink, ball, (None, Motion::default(), None));
    // Keep a continuous rim over the axle, even when the whole diagram
    // is less than 200 CSS pixels tall. Leave the lightning bolt visible.
    let end = path[path.len() - 1];
    ink.ring((end, 12.), (7., rgb(DEEP)));
    ink.ring((end, 12.), (4., rgb(0xffc461)));
    if !example.example().aims_at_spinner() {
        ink.disc((end, 4.5), rgb(ICE));
    }
}

fn step(current: Signal<Selection>, earlier: bool) -> View {
    let disabled = move || {
        let s = current.get();
        if earlier {
            s.index == 0
        } else {
            s.index + 1 == s.shots().len()
        }
    };
    button()
        .label(if earlier {
            "Earlier flip"
        } else {
            "Later flip"
        })
        .w(px(52.))
        .disabled(disabled)
        .opacity(move || if disabled() { 0.4_f32 } else { 1.0_f32 })
        .on_press(move || {
            if !disabled() {
                current.update(|s| if earlier { s.index -= 1 } else { s.index += 1 });
            }
        })
        .child(icon(if earlier { Icon::Back } else { Icon::Arrow }, CYAN))
}

fn controls(current: Signal<Selection>) -> View {
    let mut sides = row().gap_2();
    for (side, name) in [(Left, "Left catch"), (Right, "Right catch")] {
        let selected = move || current.get().side == side;
        sides = sides.child(
            pad_button()
                .flex_1()
                .bg(move || rgb(if selected() { CYAN } else { DEEP }))
                .border_color(move || rgb(if selected() { CYAN } else { BORDER }))
                .on_press(move || {
                    let ramp = current.get_untracked().example().aims_at_spinner();
                    current.set(Selection::initial(side, ramp));
                })
                .child(
                    typeface(name, 14., ICE)
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || rgb(if selected() { DEEP } else { ICE })),
                ),
        );
    }
    let detail = view()
        .flex_1()
        .items_center()
        .gap_1()
        .child(
            typeface(move || current.get().example().name, 16., ICE).font_weight(FontWeight::BOLD),
        )
        .child(
            digits(
                move || {
                    let ms = (current.get().example().roll * 1000 + TICKS_PER_SECOND / 2)
                        / TICKS_PER_SECOND;
                    format!("Flip at {ms} ms")
                },
                13.,
            )
            .text_color(rgb(PEACH)),
        );
    view()
        .gap_2()
        .child(sides)
        .child(
            row()
                .child(step(current, true))
                .child(detail)
                .child(step(current, false)),
        )
        .child(
            typeface(move || current.get().example().cue, 14., ICE)
                .text_center()
                .min_h(px(38.)),
        )
}

fn detail(current: Signal<Selection>, setup: Memo<Table>) -> View {
    view()
        .relative()
        .w(px(160.))
        .h(px(76.))
        .child(layer(move || {
            let ball = setup.get();
            let bat = ball.flippers()[current.get().side as usize];
            let a = screen(bat.pivot);
            let b = screen(bat.tip);
            let mut ink = Ink::new();
            ink.add(|p| {
                p.translate(80., 32.)
                    .scale(1.8, 1.8)
                    .translate(-(a.0 + b.0) / 2., -a.1 - 6.)
            });
            live::flipper(&mut ink, bat, false);
            live::ball(&mut ink, ball.position(), 0.);
            ink.0
        }))
}

pub(crate) fn shot_map((width, height): Pos, refill: Option<Side>) -> View {
    let current = signal(Selection::initial(
        refill.unwrap_or(Right),
        refill.is_some(),
    ));
    let setup = computed(move || current.get().setup());
    let area = signal((0., 0.));
    let diagram = view()
        .relative()
        .flex_1()
        .min_h(px(0.))
        .min_w(px(0.))
        .on_layout(move |bounds: &Bounds<Points>| {
            area.set((bounds.size.width.0, bounds.size.height.0))
        })
        .child(layer(move || {
            let mut ink = stage(area.get());
            draw(&mut ink, current.get(), setup.get());
            ink.0
        }));
    let panel = view()
        .gap_2()
        .child(
            row()
                .justify_between()
                .child(label("SHOT MAP").text_color(rgb(CYAN)))
                .child(
                    digits(
                        move || {
                            let shot = current.get();
                            format!("{} / {}", shot.index + 1, shot.shots().len())
                        },
                        12.,
                    )
                    .text_color(rgb(MUTED)),
                ),
        )
        .child(controls(current))
        .child((height >= 520.).then(|| row().justify_center().child(detail(current, setup))))
        .child(typeface("Time from releasing a settled catch.", 12., MUTED).text_center());
    if width >= 550. {
        row()
            .flex_1()
            .min_h(px(0.))
            .gap_3()
            .child(diagram.h_full())
            .child(panel.flex_1())
    } else {
        view()
            .flex_1()
            .min_h(px(0.))
            .gap_2()
            .child(panel)
            .child(diagram)
    }
}
