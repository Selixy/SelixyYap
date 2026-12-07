use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{
    gift::{GiftPlan, Price},
    i18n::tr,
    money,
};
use selixyyap_gpui_kit::{DISPLAY_FONT, GIFT_STRONG_INK, color, metrics, rgb_color, theme};

use super::view::Tier;

fn price(
    amount: &Price,
    per: &'static str,
    (size, line, ink): (f32, f32, Hsla),
    cx: &App,
) -> impl IntoElement + use<> {
    let written = money(amount.amount, amount.exponent, &amount.currency);
    div()
        .flex()
        .items_baseline()
        .h(px(line))
        .child(
            div()
                .text_size(px(size))
                .line_height(px(line))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(written),
        )
        .child(
            div()
                .when(size > metrics::TEXT_SIZE, |per| {
                    per.relative().top(px(-metrics::GIFT_PER_LIFT))
                })
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme(cx).secondary))
                .child(tr(per)),
        )
}

pub(super) fn head(tier: Tier, plan: &GiftPlan, cx: &App) -> impl IntoElement + use<> {
    let name = match tier {
        Tier::Nitro => "NITRO",
        Tier::Basic => "NITRO BASIC",
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .mb(px(metrics::SPACE_XS))
                .text_size(px(metrics::GIFT_TITLE_SIZE))
                .line_height(px(metrics::GIFT_TITLE_LINE))
                .font_family(DISPLAY_FONT)
                .font_weight(FontWeight::BOLD)
                .italic()
                .text_color(rgb_color(GIFT_STRONG_INK))
                .child(name),
        )
        .child(price(
            &plan.monthly,
            "gift_shop.per_month",
            (
                metrics::GIFT_PRICE_SIZE,
                metrics::GIFT_PRICE_LINE,
                rgb_color(GIFT_STRONG_INK),
            ),
            cx,
        ))
        .child(price(
            &plan.yearly,
            "gift_shop.per_year",
            (
                metrics::TEXT_SIZE,
                metrics::NAV_LINE_HEIGHT,
                color(theme(cx).secondary),
            ),
            cx,
        ))
}
