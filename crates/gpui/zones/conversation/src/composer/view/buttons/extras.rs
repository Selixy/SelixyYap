use gpui::{Context, IntoElement};
use selixyyap_core::{
    application::{Action, GiftShopInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, HoverTip, Icon, IconButton, metrics};

use crate::composer::Composer;

pub(super) fn gift(cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let open = cx.listener(|composer, _, _, cx| {
        let action = Action::GiftShop(GiftShopInput::Open);
        composer
            .session
            .update(cx, |session, cx| session.dispatch(action, cx));
    });
    let face = IconButton::new("composer-gift", Icon::Gift)
        .size(ButtonSize::Sm)
        .plain()
        .hover_ground()
        .on_click(open);
    HoverTip::new("composer-gift-tip", tr("gift_shop.tooltip"), face)
        .wrapped(metrics::GIFT_TOOLTIP_WIDTH)
}

pub(super) fn apps(cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let start = cx.listener(|composer, _, window, cx| composer.insert("/", window, cx));
    IconButton::new("composer-apps", Icon::Apps)
        .size(ButtonSize::Sm)
        .plain()
        .hover_ground()
        .tooltip(tr("common.apps"))
        .on_click(start)
}
