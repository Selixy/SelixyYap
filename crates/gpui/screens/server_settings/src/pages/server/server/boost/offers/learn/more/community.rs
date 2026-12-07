use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, img, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{
    BOOST_INK, BOOST_PAGE_SECONDARY, Glyph, Icon, fetched_file, metrics, rgb_color, wash_color,
};

use crate::common::{Ui, stack};

#[derive(Clone, Copy)]
enum Mark {
    Own(Icon),
    Fetched(&'static str),
}

const CARDS: [(Mark, &str); 4] = [
    (
        Mark::Own(Icon::Boost),
        "server_settings.boost.learn_member_icon",
    ),
    (
        Mark::Fetched("boost-badge"),
        "server_settings.boost.learn_profile_badge",
    ),
    (
        Mark::Own(Icon::RoleShield),
        "server_settings.boost.learn_booster_role",
    ),
    (
        Mark::Fetched("boost-heart"),
        "server_settings.boost.learn_show_support",
    ),
];

fn card(ui: Ui<'_>, (mark, key): (Mark, &'static str)) -> Div {
    let side = metrics::BOOST_COMMUNITY_MARK;
    let drawn = match mark {
        Mark::Own(icon) => Some(
            Glyph::new(icon)
                .size(side)
                .color(rgb_color(BOOST_PAGE_SECONDARY))
                .into_any_element(),
        ),
        Mark::Fetched(name) => fetched_file(ui.cx, "illustrations", name)
            .map(|file| img(file).size(px(side)).into_any_element()),
    };
    stack()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .w(px(metrics::BOOST_COMMUNITY_WIDTH))
        .p(px(metrics::SPACE_LG))
        .rounded(px(metrics::RADIUS_LG))
        .border(px(metrics::BORDER))
        .border_color(wash_color(metrics::BOOST_TIER_WASH))
        .child(div().size(px(side)).children(drawn))
        .child(
            div()
                .text_center()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb_color(BOOST_PAGE_SECONDARY))
                .child(tr(key)),
        )
}

pub(crate) fn community(ui: Ui<'_>) -> AnyElement {
    let title = div()
        .text_size(px(metrics::HEADING_XXL_TEXT_SIZE))
        .line_height(px(metrics::HEADING_XXL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb_color(BOOST_INK))
        .child(tr("server_settings.boost.learn_community_title"));
    stack()
        .items_center()
        .gap(px(metrics::SPACE_XL))
        .pt(px(metrics::BOOST_COMMUNITY_TOP))
        .child(title)
        .child(
            div()
                .flex()
                .gap(px(metrics::SPACE_LG))
                .children(CARDS.map(|shown| card(ui, shown))),
        )
        .into_any_element()
}
