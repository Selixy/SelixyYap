use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::{fill, tr};
use selixyyap_gpui_kit::{
    BOOST_INK, BOOST_PAGE_MUTED, BOOST_PAGE_SECONDARY, Glyph, Icon, metrics, rgb_color, wash_color,
};

use super::frame::{frame, recommended};
use super::values::{ROWS, Row, Value};
use crate::common::stack;

const TIERS: [(&str, u32); 4] = [
    ("server_settings.boost.learn_unboosted", 0),
    ("server_settings.boost.learn_level_1", 2),
    ("server_settings.boost.learn_level_2", 7),
    ("server_settings.boost.learn_level_3", 14),
];

fn cell() -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .w(px(metrics::BOOST_TABLE_COLUMN))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
}

fn name_cell() -> Div {
    cell().items_start().px(px(metrics::SPACE_MD))
}

fn head() -> Div {
    let title = |key| {
        div()
            .text_size(px(metrics::HEADING_LG_TEXT_SIZE))
            .line_height(px(metrics::HEADING_LG_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .child(tr(key))
    };
    let tiers = TIERS.iter().map(|(name, boosts)| {
        let count = match boosts {
            0 => tr("server_settings.boost.learn_no_boosts").to_string(),
            boosts => fill(
                tr("server_settings.boost.learn_boosts"),
                &[&boosts.to_string()],
            ),
        };
        cell().child(title(name)).child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(rgb_color(BOOST_PAGE_SECONDARY))
                .child(count),
        )
    });
    div()
        .flex()
        .h(px(metrics::BOOST_TABLE_HEAD))
        .child(name_cell().child(title("server_settings.boost.learn_row_perks")))
        .children(tiers)
}

fn line((key, values): &Row) -> Div {
    let shown = values.iter().enumerate().map(|(tier, value)| {
        let (ink, weight) = match tier {
            0 => (rgb_color(BOOST_PAGE_SECONDARY), FontWeight::MEDIUM),
            _ => (rgb_color(BOOST_INK), FontWeight::SEMIBOLD),
        };
        let mark = |icon, side, ink| Glyph::new(icon).size(side).color(ink);
        match (value, value.words()) {
            (_, Some(words)) => cell().text_color(ink).font_weight(weight).child(words),
            (Value::Yes, None) => {
                cell().child(mark(Icon::Check, metrics::ICON, rgb_color(BOOST_INK)))
            }
            (_, None) => cell().child(mark(
                Icon::X,
                metrics::ICON_MEDIUM,
                rgb_color(BOOST_PAGE_MUTED),
            )),
        }
    });
    div()
        .flex()
        .min_h(px(metrics::BOOST_TABLE_ROW))
        .py(px(metrics::SPACE_MD))
        .border_t(px(metrics::BORDER))
        .border_color(wash_color(metrics::BOOST_TIER_WASH))
        .child(
            name_cell()
                .text_color(rgb_color(BOOST_PAGE_SECONDARY))
                .font_weight(FontWeight::MEDIUM)
                .child(tr(key)),
        )
        .children(shown)
}

pub(crate) fn comparison() -> AnyElement {
    let title = div()
        .text_size(px(metrics::HEADING_XXL_TEXT_SIZE))
        .line_height(px(metrics::HEADING_XXL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("server_settings.boost.learn_compare_title"));
    stack()
        .gap(px(metrics::BOOST_TABLE_TOP))
        .items_center()
        .pt(px(metrics::BOOST_PAGE_END))
        .text_color(rgb_color(BOOST_INK))
        .child(title)
        .child(
            stack()
                .gap_0()
                .relative()
                .w(px(metrics::BOOST_TABLE_COLUMN * 5.0))
                .child(head())
                .children(ROWS.iter().map(line))
                .child(frame())
                .child(recommended()),
        )
        .into_any_element()
}
