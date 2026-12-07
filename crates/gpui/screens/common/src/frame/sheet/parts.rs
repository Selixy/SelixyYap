use gpui::{
    AnyElement, App, ClickEvent, Div, ParentElement, Pixels, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{EscapeButton, Scrollbar, Scroller, metrics};

use super::sheet::Layout;
use crate::ui::Ui;

pub(super) fn side<S>(ui: Ui<'_, S>, nav: Vec<AnyElement>) -> Div {
    let nav = div()
        .flex()
        .flex_col()
        .children(nav);
    let scroller = Scroller::new("settings-nav")
        .bar(Scrollbar::ThinFade)
        .pt(px(metrics::LAYER_NAV_TOP))
        .pl(px(metrics::LAYER_NAV_INSET))
        .pr(px(metrics::LAYER_NAV_END))
        .pb(px(metrics::SPACE_LG))
        .child(nav);
    div()
        .flex()
        .flex_1()
        .justify_end()
        .min_w(px(metrics::LAYER_SIDE_WIDTH))
        .pr(px(metrics::SPACE_XS))
        .h_full()
        .bg(ui.ink(|theme| theme.sidebar))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(metrics::LAYER_NAV_WIDTH))
                .h_full()
                .child(scroller),
        )
}

pub(super) fn column(layout: Layout, content: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .when(layout != Layout::Bare, |column| {
            column
                .gap(px(metrics::SPACE_MD))
                .pt(px(metrics::LAYER_TOP))
                .pb(px(metrics::LAYER_TOP))
        })
        .when(layout != Layout::Scroll, |column| {
            column
                .flex_1()
                .min_h_0()
        })
        .children(content)
}

pub(super) fn escape(
    width: Pixels,
    close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .absolute()
        .top_0()
        .left(width)
        .pl(px(metrics::LAYER_CONTENT_INSET))
        .pt(px(metrics::LAYER_TOP))
        .child(EscapeButton::new("settings-close", tr("common.esc")).on_click(close))
}

pub(super) fn bottom_bar(bar: AnyElement, layout: Layout, width: Pixels) -> Div {
    div()
        .flex_none()
        .pb(px(metrics::SPACE_MD))
        .when(layout == Layout::Scroll, |shell| {
            shell
                .w(width)
                .pl(px(metrics::LAYER_CONTENT_INSET))
        })
        .child(bar)
}
