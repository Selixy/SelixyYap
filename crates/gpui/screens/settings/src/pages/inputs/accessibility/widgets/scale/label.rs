use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use super::{Anchor, Mark, fraction, offset};
use crate::common::Ui;

pub(super) fn label(ui: Ui<'_>, mark: Mark) -> AnyElement {
    let ink = if mark.current {
        ui.ink(|theme| theme.text)
    } else {
        ui.ink(|theme| theme.secondary)
    };
    let words = div()
        .absolute()
        .top(px(0.))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(ink)
        .child(mark.label.clone());
    match mark.anchor {
        Anchor::Start => words.left(px(0.)).into_any_element(),
        Anchor::End => words.right(px(0.)).into_any_element(),
        Anchor::Middle => words
            .left(fraction(offset(mark.share)))
            .ml(px(-metrics::SCALE_MARK_WIDTH / 2.0))
            .w(px(metrics::SCALE_MARK_WIDTH))
            .text_center()
            .into_any_element(),
    }
}
