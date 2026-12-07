// The header and the footer of a modal, as Discord's dialogs draw them.
use gpui::{
    AnyElement, App, Div, FontWeight, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};

use crate::{ButtonSize, Dismiss, Icon, IconButton, color, metrics, theme};

pub(super) fn close_button(dismiss: Dismiss, (bar, boxed): (bool, bool)) -> IconButton {
    let button = IconButton::new("modal-close", Icon::X);
    let button = match boxed {
        true => button.secondary(),
        false => button.plain().size(ButtonSize::Md),
    };
    button
        .when(bar, |button| button.glyph_size(metrics::ICON_MEDIUM))
        .on_click(move |_, window, cx| dismiss(window, cx))
}

pub(super) fn header(
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    (centered, wide): (bool, bool),
    cx: &App,
) -> Option<Div> {
    if title.is_none() && subtitle.is_none() {
        return None;
    }
    let secondary = color(theme(cx).secondary);
    let (size, line, weight) = if centered {
        (
            metrics::DISPLAY_TEXT_SIZE,
            metrics::DISPLAY_LINE_HEIGHT,
            FontWeight::BOLD,
        )
    } else {
        (
            metrics::TITLE_TEXT_SIZE,
            metrics::TITLE_LINE_HEIGHT,
            FontWeight::SEMIBOLD,
        )
    };
    let reserve = px(metrics::MODAL_CLOSE + metrics::MODAL_CLOSE_INSET);
    let title = title.map(|title| {
        div()
            .when(wide, |title| title.pr(reserve))
            .text_size(px(size))
            .line_height(px(line))
            .font_weight(weight)
            .child(title)
    });
    let subtitle = subtitle.map(|subtitle| {
        div()
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::NAV_LINE_HEIGHT))
            .text_color(secondary)
            .child(subtitle)
    });
    Some(
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_LG))
            .pt(px(metrics::SPACE_LG))
            .when(centered, |header| header.items_center().text_center())
            .when(!centered && !wide, |header| header.pr(reserve))
            .children(title)
            .children(subtitle),
    )
}

pub(super) fn footer(content: Vec<AnyElement>, bar: bool) -> Option<Div> {
    if content.is_empty() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_none()
            .justify_end()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .p(px(metrics::SPACE_LG))
            .when(bar, |footer| footer.pt(px(metrics::SPACE_MD)))
            .children(content),
    )
}

pub(super) fn corner(button: IconButton) -> Div {
    div()
        .absolute()
        .top(px(metrics::MODAL_CLOSE_INSET))
        .right(px(metrics::MODAL_CLOSE_INSET))
        .child(button)
}
