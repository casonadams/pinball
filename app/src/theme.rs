use nsh_core::prelude::*;

pub const ICE: u32 = 0xeff8ff;
pub const CYAN: u32 = 0x5df4de;
pub const PEACH: u32 = 0xffad6b;
pub const MUTED: u32 = 0xa3b6d3;
pub const DEEP: u32 = 0x06142a;
pub const BORDER: u32 = 0x314661;

pub fn row() -> View {
    view().flex_row().items_center()
}

pub fn typeface(content: impl IntoReactive<SharedString>, size: f32, color: u32) -> Text {
    text(content).text_size(px(size)).text_color(rgb(color))
}

pub fn label(content: impl IntoReactive<SharedString>) -> Text {
    typeface(content, 11., MUTED)
        .font_weight(FontWeight::BOLD)
        .letter_spacing(px(1.7))
}

pub fn digits(content: impl IntoReactive<SharedString>, size: f32) -> Text {
    typeface(content, size, ICE)
        .font_weight(FontWeight::BOLD)
        .tabular_nums()
}

pub fn tile() -> View {
    view()
        .rounded(px(17.))
        .border_1()
        .border_color(rgba(0x7ca6dc40))
        .bg(rgba(0x101e36db))
}

pub fn rule() -> View {
    view().h(px(1.)).bg(rgba(0x779ed339))
}

pub fn pad_button() -> View {
    row()
        .min_h(px(44.))
        .min_w(px(44.))
        .flex_shrink(0.)
        .justify_center()
        .gap_2()
        .rounded(px(12.))
        .border_2()
        .cursor_pointer()
        .focus_visible(|s| s.border_color(rgb(0xffd277)))
}

fn menu_button(rest: (u32, u32), hover: (u32, u32), pressed: u32) -> View {
    pad_button()
        .bg(rgb(rest.0))
        .border_color(rgb(rest.1))
        .hover(move |s| s.bg(rgb(hover.0)).border_color(rgb(hover.1)))
        .active(move |s| s.bg(rgb(pressed)))
}

pub fn button() -> View {
    menu_button((0x162943, 0x2b415f), (0x223b59, 0x507393), 0x305672)
}

pub fn accent() -> View {
    menu_button((CYAN, CYAN), (0x96ffec, 0xaefff1), 0x3ac8bf)
        .focus_visible(|s| s.border_color(rgb(0xffbe63)))
}

pub fn keycap(content: impl IntoReactive<SharedString>) -> View {
    row()
        .min_w(px(29.))
        .h(px(28.))
        .px_2()
        .justify_center()
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(0x435778))
        .bg(rgb(0x20334d))
        .child(typeface(content, 13., ICE).font_weight(FontWeight::SEMIBOLD))
}
