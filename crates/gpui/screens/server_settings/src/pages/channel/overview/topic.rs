use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use crate::{
    common::{Ui, entry},
    pages::channel::frame::TOPIC,
};

pub(super) fn topic(ui: Ui<'_>, written: &str, left: Option<i64>, ready: bool) -> AnyElement {
    let count = left.map(|left| {
        div()
            .absolute()
            .right(px(metrics::TOPIC_COUNT_RIGHT))
            .bottom(px(metrics::TOPIC_COUNT_BOTTOM))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ui.ink(|theme| theme.text))
            .child(left.to_string())
    });
    div()
        .relative()
        .w_full()
        .child(entry(ui, (TOPIC, ""), written, ready))
        .children(count)
        .into_any_element()
}
