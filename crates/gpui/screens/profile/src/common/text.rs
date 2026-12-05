use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

pub fn heading(label: impl Into<SharedString>, locked: bool, cx: &App) -> Div {
    let theme = theme(cx);
    let lock = locked.then(|| {
        Glyph::new(Icon::Lock)
            .size(metrics::ICON_SMALL)
            .color(color(theme.muted))
    });
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::BOLD)
        .text_color(color(theme.text))
        .child(label.into())
        .children(lock)
}
