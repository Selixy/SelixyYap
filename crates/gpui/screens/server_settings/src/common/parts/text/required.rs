use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{danger_text_color, metrics};

use super::words::heading;
use crate::common::{Ui, note};

pub(crate) fn required_group(
    ui: Ui<'_>,
    words: impl Into<SharedString>,
    about: Option<SharedString>,
    part: impl IntoElement,
) -> AnyElement {
    let star = div()
        .font_weight(gpui::FontWeight::NORMAL)
        .text_color(danger_text_color(ui.cx))
        .child("*");
    let title = heading(ui, words)
        .flex()
        .gap(px(metrics::SPACE_XXS))
        .child(star);
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XXS))
        .child(title)
        .children(about.map(|about| note(ui, about)))
        .child(div().pt(px(metrics::SPACE_XXS)).child(part))
        .into_any_element()
}
