use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_expressions::RAIL_WIDTH;
use selixyyap_gpui_kit::{
    Glyph, Icon, Scrollbar, Scroller, Tooltip, border_wash_color, card_rest, color, metrics,
    plain_theme, strong_text, theme,
};
use selixyyap_theme::backdrop::NORMAL_BORDER_WASH;

use crate::conversation::overlay::picker::Picker;

pub(super) const MARK: f32 = 32.0;

const BUTTON: f32 = 32.0;
const GAP: f32 = 8.0;
const TIGHT_GAP: f32 = 2.0;
const PILL_WIDTH: f32 = 4.0;
const PILL_HEIGHT: f32 = 24.0;
const SHORTCUT: f32 = 48.0;

fn unicode_shortcut(index: usize, cx: &Context<'_, Picker>) -> impl IntoElement + use<> {
    div()
        .id("picker-unicode")
        .occlude()
        .absolute()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .justify_center()
        .w(px(RAIL_WIDTH))
        .h(px(SHORTCUT))
        .bg(color(plain_theme(cx).chat))
        .border_t_1()
        .border_color(border_wash_color(NORMAL_BORDER_WASH, cx))
        .cursor_pointer()
        .child(
            Glyph::new(Icon::Smile)
                .size(metrics::ICON)
                .color(color(theme(cx).secondary)),
        )
        .on_click(cx.listener(move |picker, _, _, cx| picker.jump(index, cx)))
}

fn pill(cx: &Context<'_, Picker>) -> impl IntoElement + use<> {
    div()
        .absolute()
        .left(px(-GAP))
        .top(px((BUTTON - PILL_HEIGHT) / 2.0))
        .w(px(PILL_WIDTH))
        .h(px(PILL_HEIGHT))
        .rounded_r(px(PILL_WIDTH))
        .bg(color(strong_text(cx)))
}

pub(super) fn rail(
    marks: Vec<(AnyElement, String, bool)>,
    current: Option<usize>,
    unicode: Option<usize>,
    handle: &ScrollHandle,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let hover = color(theme(cx).hover);
    let active = color(card_rest(cx));
    let buttons = marks.into_iter().enumerate().map(|(index, (mark, name, tight))| {
        let button = div()
            .id(("picker-section", index))
            .relative()
            .mb(px(if tight { TIGHT_GAP } else { GAP }))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(BUTTON))
            .rounded(px(metrics::RADIUS_XS))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(mark)
            .tooltip(Tooltip::text(name))
            .on_click(cx.listener(move |picker, _, _, cx| picker.jump(index, cx)));
        if current == Some(index) {
            button.bg(active).child(pill(cx))
        } else {
            button
        }
    });
    let column = div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .pt(px(GAP))
        .children(buttons);
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(RAIL_WIDTH))
        .h_full()
        .bg(color(plain_theme(cx).chat))
        .child(
            Scroller::new("picker-rail")
                .bar(Scrollbar::None)
                .track(handle)
                .child(column),
        )
        .children(unicode.map(|index| unicode_shortcut(index, cx)))
        .into_any_element()
}
