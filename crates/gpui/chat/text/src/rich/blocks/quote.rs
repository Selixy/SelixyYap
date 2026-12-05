use gpui::{AnyElement, Div, ParentElement, Styled, div, px, relative};
use selixyyap_gpui_kit::{Theme, color};
use selixyyap_markdown::Part;

const BAR_WIDTH: f32 = 4.0;
const BAR_RADIUS: f32 = 2.0;
const START_PADDING: f32 = 12.0;
const END_PADDING: f32 = 8.0;
const MAX_WIDTH: f32 = 0.9;

pub(super) fn quoted(shown: AnyElement, part: &Part, theme: &Theme) -> Div {
    let top = px(if part.quote_start { BAR_RADIUS } else { 0.0 });
    let bottom = px(if part.quote_end { BAR_RADIUS } else { 0.0 });
    let bar = div()
        .flex_none()
        .w(px(BAR_WIDTH))
        .bg(color(theme.reply_spine))
        .rounded_tl(top)
        .rounded_tr(top)
        .rounded_bl(bottom)
        .rounded_br(bottom);
    let content = div()
        .flex_1()
        .min_w_0()
        .pt(px(part.padding))
        .pl(px(START_PADDING))
        .pr(px(END_PADDING))
        .child(shown);
    div()
        .flex()
        .flex_row()
        .w_full()
        .max_w(relative(MAX_WIDTH))
        .child(bar)
        .child(content)
}
