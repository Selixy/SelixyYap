use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_expressions::{EMOJI_INSET, Rect};
use selixyyap_gpui_kit::metrics;

use crate::conversation::overlay::picker::tabs::grid::placed;

const MARK_GAP: f32 = 4.0;

pub(super) fn section_title(
    at: Rect,
    mark: Option<AnyElement>,
    name: String,
    ink: gpui::Hsla,
) -> Div {
    placed(at)
        .flex()
        .items_center()
        .gap(px(MARK_GAP))
        .px(px(EMOJI_INSET))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .children(mark)
        .child(div().min_w_0().truncate().child(name).into_any_element())
}
