use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::{fill, tr};
use selixyyap_gpui_kit::{
    BOOST_INK, BOOST_PAGE_CARD, BOOST_PAGE_MUTED, Glyph, Icon, metrics, rgb_color, wash_color,
};

use super::rail::rail;
use super::{TIERS, Tier};
use crate::common::{Ui, stack};

fn words(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

fn badge(boosts: u32) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(metrics::BOOST_TIER_BADGE))
        .px(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(wash_color(metrics::BOOST_TIER_WASH))
        .child(Glyph::new(Icon::Boost).size(metrics::ICON_SMALL))
        .child(words(fill(
            tr("server_settings.boost.learn_boosts"),
            &[&boosts.to_string()],
        )))
}

fn head(tier: &Tier) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(metrics::HEADING_XL_TEXT_SIZE))
                .line_height(px(metrics::HEADING_XL_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb_color(BOOST_PAGE_MUTED))
                .child(tr(tier.name)),
        )
        .child(badge(tier.boosts))
}

fn card(ui: Ui<'_>, tier: &Tier) -> Div {
    let perks = tier.perks.iter().map(|(icon, key)| {
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(
                Glyph::new(*icon)
                    .size(metrics::ICON_MEDIUM)
                    .color(rgb_color(BOOST_PAGE_MUTED)),
            )
            .child(words(tr(key)))
    });
    let body = stack()
        .gap(px(metrics::SPACE_SM))
        .px(px(metrics::SPACE_LG))
        .pt(px(metrics::SPACE_LG))
        .pb(px(metrics::SPACE_LG))
        .child(head(tier))
        .children(perks)
        .child(
            words(tr("server_settings.boost.learn_and_more"))
                .text_color(rgb_color(BOOST_PAGE_MUTED)),
        );
    stack()
        .gap_0()
        .w(px(metrics::BOOST_TIER_WIDTH))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_LG))
        .border(px(metrics::BORDER))
        .border_color(wash_color(metrics::BOOST_TIER_WASH))
        .bg(rgb_color(BOOST_PAGE_CARD))
        .child(rail(ui, tier))
        .child(body)
}

pub(crate) fn tiers(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .justify_center()
        .pt(px(metrics::SPACE_XL))
        .gap(px(metrics::SPACE_LG))
        .text_color(rgb_color(BOOST_INK))
        .children(TIERS.iter().map(|tier| card(ui, tier)))
        .into_any_element()
}
