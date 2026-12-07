use gpui::{App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::view::Tier;

const NITRO: [(Icon, &str); 6] = [
    (Icon::GiftUpload, "gift_shop.uploads"),
    (Icon::GiftEmoji, "gift_shop.emoji"),
    (Icon::GiftSuperReaction, "gift_shop.super_reactions"),
    (Icon::GiftStreaming, "gift_shop.streaming"),
    (Icon::GiftBoost, "gift_shop.boosts"),
    (Icon::GiftProfile, "gift_shop.profiles"),
];

const BASIC: [(Icon, &str); 4] = [
    (Icon::GiftUpload, "gift_shop.basic_uploads"),
    (Icon::GiftEmoji, "gift_shop.emoji"),
    (Icon::GiftSuperReaction, "gift_shop.super_reactions"),
    (Icon::GiftBadge, "gift_shop.basic_badge"),
];

pub(super) fn perks(tier: Tier, cx: &App) -> impl IntoElement + use<> {
    let ink = color(theme(cx).text);
    let shown: &[(Icon, &str)] = match tier {
        Tier::Nitro => &NITRO,
        Tier::Basic => &BASIC,
    };
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .children(shown.iter().map(|&(icon, key)| {
            div()
                .flex()
                .items_center()
                .gap(px(metrics::GIFT_PERK_GAP))
                .h(px(metrics::NAV_LINE_HEIGHT))
                .text_size(px(metrics::TEXT_SIZE))
                .child(Glyph::new(icon).size(metrics::GIFT_PERK_ICON).color(ink))
                .child(tr(key))
        }))
}
