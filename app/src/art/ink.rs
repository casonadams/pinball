use std::f32::consts::TAU;

use nsh_core::{
    canvas::{CanvasGradient, CanvasTextAlign, LineCap, LineJoin},
    element::CanvasPaint,
    prelude::*,
};

pub type Pos = (f32, f32);

pub fn screen((x, y): Pos) -> Pos {
    // The playfield narrows at the far rail. Use the same perspective for
    // the moving ball, the raised tracks and the bed underneath them.
    let center = super::FOCUS.0;
    (
        center + (x - center) * (0.9 + 0.1 * y / pinball_core::HEIGHT),
        y,
    )
}

/// Orthographic lift above the sloping playfield, shared by the ball and rails.
pub fn elevated(position: Pos, height: f32) -> Pos {
    let (x, y) = screen(position);
    (x - height * 0.08, y - height * 0.52)
}

pub fn at((x, y): Pos) -> Point<Points> {
    point(px(x), px(y))
}

pub fn linear(from: Pos, to: Pos, colors: &[u32]) -> CanvasGradient {
    let mut gradient = CanvasGradient::linear(at(from), at(to));
    for (i, color) in colors.iter().enumerate() {
        gradient = gradient.add_color_stop(
            percentage(i as f32 / (colors.len() - 1) as f32),
            rgb(*color),
        );
    }
    gradient
}

pub fn sphere(center: Pos, radius: f32, colors: &[u32]) -> CanvasGradient {
    let light = (center.0 - radius * 0.3, center.1 - radius * 0.4);
    let mut gradient = CanvasGradient::radial(at(light), px(0.0), at(center), px(radius));
    for (i, color) in colors.iter().enumerate() {
        gradient = gradient.add_color_stop(
            percentage(i as f32 / (colors.len() - 1) as f32),
            rgb(*color),
        );
    }
    gradient
}

pub struct Ink(pub Painter);

impl Ink {
    pub fn new() -> Self {
        Self(
            Painter::new()
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round),
        )
    }

    pub fn add(&mut self, draw: impl FnOnce(Painter) -> Painter) {
        self.0 = draw(std::mem::take(&mut self.0));
    }

    pub fn line(&mut self, path: &[Pos], (width, paint): (f32, impl Into<CanvasPaint>)) {
        self.add(|p| {
            trace(p, path)
                .line_width(width)
                .stroke_style(paint)
                .stroke()
        });
    }

    pub fn shape(&mut self, path: &[Pos], paint: impl Into<CanvasPaint>) {
        self.add(|p| trace(p, path).close_path().fill_style(paint).fill());
    }

    pub fn clip(&mut self, path: &[Pos]) {
        self.add(|p| trace(p.save(), path).close_path().clip());
    }

    pub fn local(&mut self, (x, y): Pos, angle: f32) {
        self.add(|p| p.save().translate(x, y).rotate(angle));
    }

    pub fn restore(&mut self) {
        self.add(Painter::restore);
    }

    fn curve(&mut self, ((x, y), r, from, to): (Pos, f32, f32, f32)) {
        self.add(|p| p.begin_path().arc(x, y, r, from, to));
    }

    pub fn disc(&mut self, (center, r): (Pos, f32), fill: impl Into<CanvasPaint>) {
        self.curve((center, r, 0., TAU));
        self.add(|p| p.fill_style(fill).fill());
    }

    pub fn ring(&mut self, (center, r): (Pos, f32), style: (f32, impl Into<CanvasPaint>)) {
        self.arc((center, r, 0., TAU), style);
    }

    pub fn arc(
        &mut self,
        segment: (Pos, f32, f32, f32),
        (width, paint): (f32, impl Into<CanvasPaint>),
    ) {
        self.curve(segment);
        self.add(|p| p.stroke_style(paint).line_width(width).stroke());
    }

    pub fn glow(&mut self, (center, radius): (Pos, f32), color: u32) {
        let gradient = CanvasGradient::radial(at(center), px(0.0), at(center), px(radius))
            .add_color_stop(percentage(0.), rgba(color))
            .add_color_stop(percentage(1.), rgba(color & 0xffffff00));
        self.disc((center, radius), gradient);
    }

    pub fn word(&mut self, (name, (x, y)): (&str, Pos), (height, color): (u8, u32)) {
        self.add(|p| {
            p.fill_color(rgb(color))
                .font(&format!("800 {height}px sans-serif"))
                .text_align(CanvasTextAlign::Center)
                .fill_text(name, x, y)
        });
    }

    pub fn spark(&mut self, ((x, y), radius): (Pos, f32), color: u32) {
        let tip = radius * 0.18;
        self.shape(
            &[
                (x, y - radius),
                (x + tip, y - tip),
                (x + radius * 0.8, y),
                (x + tip, y + tip),
                (x, y + radius),
                (x - tip, y + tip),
                (x - radius * 0.8, y),
                (x - tip, y - tip),
            ],
            rgb(color),
        );
    }
}

fn trace(p: Painter, path: &[Pos]) -> Painter {
    let mut p = p.begin_path().move_to(path[0].0, path[0].1);
    for &(x, y) in &path[1..] {
        p = p.line_to(x, y);
    }
    p
}
