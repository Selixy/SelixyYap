use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use selixyyap_core::{
    application::{Action, GiftShopInput},
    gift::GiftPlan,
};
use selixyyap_gpui_kit::{border_subtle, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{
    art::art,
    glow::{glow, pill},
    head::head,
    perks::perks,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Tier {
    Nitro,
    Basic,
}

pub(in super::super) fn card(
    session: &Entity<Session>,
    tier: Tier,
    plan: &GiftPlan,
    trial: bool,
    cx: &App,
) -> impl IntoElement + use<> {
    let session = session.clone();
    let theme = theme(cx);
    let ground = color(theme.raised);
    let body = div()
        .id(match tier {
            Tier::Nitro => "gift-nitro",
            Tier::Basic => "gift-basic",
        })
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h(px(metrics::GIFT_CARD_HEIGHT))
        .p(px(metrics::SPACE_LG))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            let choose = Action::GiftShop(GiftShopInput::Choose);
            session.update(cx, |session, cx| session.dispatch(choose, cx));
        });
    let body = body.bg(ground);
    let body = if tier == Tier::Nitro {
        body.children(glow(cx)).children(art(cx))
    } else {
        body
    };
    let body = body
        .child(head(tier, plan, cx))
        .child(
            div()
                .flex_none()
                .h(px(metrics::GIFT_DIVIDER))
                .my(px(metrics::SPACE_MD))
                .bg(color(theme.text).opacity(metrics::GIFT_DIVIDER_OPACITY)),
        )
        .child(perks(tier, cx));
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(body)
        .children((tier == Tier::Nitro && trial).then(|| pill(cx)))
}
