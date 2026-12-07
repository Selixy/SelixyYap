use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{BOOST_INK, metrics, rgb_color};

use super::{entries::ENTRIES, item::item};
use crate::common::{Ui, stack};

pub(crate) fn faq(ui: Ui<'_>) -> AnyElement {
    let title = div()
        .text_center()
        .text_size(px(metrics::HEADING_XXL_TEXT_SIZE))
        .line_height(px(metrics::HEADING_XXL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb_color(BOOST_INK))
        .child(tr("server_settings.boost.faq_title"));
    let list = stack().gap(px(metrics::SPACE_XXS)).children(
        ENTRIES
            .iter()
            .enumerate()
            .map(|(index, keys)| item(ui, index, *keys)),
    );
    stack()
        .w_full()
        .gap(px(metrics::SPACE_XL))
        .px(px(metrics::BOOST_FAQ_SIDE))
        .pt(px(metrics::BOOST_FAQ_TOP))
        .child(title)
        .child(list)
        .into_any_element()
}
