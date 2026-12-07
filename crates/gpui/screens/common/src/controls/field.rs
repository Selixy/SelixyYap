use gpui::{AnyElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{input_ground_color, metrics};

use crate::{parts::note, ui::Ui};

pub fn boxed<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> gpui::Div {
    boxed_with(ui, None, words, None)
}

pub fn boxed_with<S>(
    ui: Ui<'_, S>,
    leading: Option<AnyElement>,
    words: impl Into<SharedString>,
    trailing: Option<SharedString>,
) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .w_full()
        .min_h(px(metrics::FIELD_MIN_HEIGHT))
        .px(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.outline_field))
        .bg(input_ground_color())
        .text_size(px(metrics::TEXT_SIZE))
        .text_color(ui.ink(|theme| theme.text))
        .children(leading)
        .child(div().flex_1().min_w_0().truncate().child(words.into()))
        .children(trailing.map(|about| note(ui, about)))
}
