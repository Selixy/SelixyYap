use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_expressions::{EMOJI_INSET, Rect};
use selixyyap_gpui_kit::{Glyph, Icon, Scrollbar, Scroller, color, metrics, theme};

use crate::conversation::overlay::picker::Picker;

pub(in crate::conversation::overlay::picker) const MARGIN: f32 = 150.0;

const STAR: f32 = 22.0;

pub(super) fn placed(at: Rect) -> Div {
    div()
        .absolute()
        .left(px(at.x))
        .top(px(at.y))
        .w(px(at.width))
        .h(px(at.height))
}

pub(in crate::conversation::overlay::picker) fn scrolled(
    handle: &ScrollHandle,
    bar: Scrollbar,
    height: f32,
    tiles: Vec<AnyElement>,
) -> AnyElement {
    let content = div().relative().w_full().h(px(height)).children(tiles);
    Scroller::new("picker-grid")
        .track(handle)
        .bar(bar)
        .child(content)
        .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn note(
    words: String,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .w_full()
        .px(px(metrics::SPACE_LG))
        .py(px(metrics::SPACE_LG))
        .text_color(color(theme(cx).muted))
        .child(words)
        .into_any_element()
}

const HEADING_GAP: f32 = 4.0;

pub(super) fn heading(
    at: Rect,
    mark: Option<AnyElement>,
    name: String,
    folded: bool,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let ink = color(theme(cx).text);
    let chevron = if folded {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let key = name.clone();
    placed(at)
        .id(SharedString::from(format!("picker-heading-{name}")))
        .flex()
        .items_center()
        .px(px(EMOJI_INSET))
        .child(
            div()
                .flex()
                .items_center()
                .min_w_0()
                .gap(px(HEADING_GAP))
                .cursor_pointer()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .children(mark)
                .child(div().min_w_0().truncate().child(name))
                .child(Glyph::new(chevron).size(metrics::ICON_SMALL).color(ink)),
        )
        .on_click(cx.listener(move |picker, _, _, cx| picker.fold(key.clone(), cx)))
        .into_any_element()
}

pub(super) fn star(index: usize, favorite: bool, cx: &Context<'_, Picker>) -> AnyElement {
    let theme = theme(cx);
    let (icon, ink) = if favorite {
        (Icon::StarFilled, theme.accent)
    } else {
        (Icon::Star, theme.secondary)
    };
    div()
        .id(("picker-star", index))
        .absolute()
        .top_0()
        .right_0()
        .flex()
        .items_center()
        .justify_center()
        .size(px(STAR))
        .rounded(px(metrics::RADIUS_XS))
        .bg(color(theme.raised))
        .cursor_pointer()
        .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(color(ink)))
        .on_click(cx.listener(move |picker, _, _, cx| {
            cx.stop_propagation();
            picker.star(index, cx);
        }))
        .into_any_element()
}
