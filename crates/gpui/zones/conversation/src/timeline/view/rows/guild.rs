use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

pub(super) fn server_intro(name: &str, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let heading = |text: String| {
        div()
            .text_size(px(metrics::HEADING_XXL_TEXT_SIZE))
            .line_height(px(metrics::HEADING_XXL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(theme.text))
            .child(text)
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .w_full()
        .mt(px(metrics::SPACE_MD))
        .mb(px(metrics::SPACE_MD))
        .pt(px(metrics::SPACE_MD))
        .child(heading(tr("timeline.view.welcome_to").to_owned()))
        .child(heading(name.to_owned()))
        .child(
            div()
                .mt(px(metrics::SPACE_XS))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .text_color(color(theme.text))
                .child(tr("timeline.view.this_is_the_beginning_of_this_server").to_owned()),
        )
        .into_any_element()
}
