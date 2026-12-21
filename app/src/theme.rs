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

pub fn button() -> View {
    view()
        .min_h(px(44.))
        .min_w(px(44.))
        .flex_shrink(0.)
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(px(12.))
        .border_2()
        .border_color(rgb(0x2b415f))
        .bg(rgb(0x162943))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x223b59)).border_color(rgb(0x507393)))
        .active(|s| s.bg(rgb(0x305672)))
        .focus_visible(|s| s.border_color(rgb(0xffd277)))
}

pub fn accent() -> View {
    button()
        .bg(rgb(CYAN))
        .border_color(rgb(CYAN))
        .hover(|s| s.bg(rgb(0x96ffec)).border_color(rgb(0xaefff1)))
        .active(|s| s.bg(rgb(0x3ac8bf)))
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
