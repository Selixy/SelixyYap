use gpui::{App, Div, Entity, FontWeight, ParentElement, Styled, div, img, px};
use selixyyap_chat::Surface;
use selixyyap_core::i18n::trn;
use selixyyap_gpui_kit::{GIFT_BANNER_WASH, metrics, rgb_color};
use selixyyap_gpui_session::Session;

pub(super) fn banner(session: &Entity<Session>, cx: &App) -> Option<Div> {
    let offer = session
        .read(cx)
        .state()
        .gift_shop
        .as_ref()?
        .offer
        .as_ref()?;
    let badge = offer.as_ref().ok()?.badge.as_ref()?;
    let chat = Session::chat(session, Surface::Timeline, cx);
    let icon = badge.icon.as_deref().and_then(|url| chat.pictures.get(url));
    let words = trn(
        "{n} gift until you get the {tier} badge!",
        "{n} gifts until you get the {tier} badge!",
        badge.remaining,
    )
    .replace("{tier}", &badge.name);
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_SM))
            .h(px(metrics::GIFT_BANNER_HEIGHT))
            .mt(px(metrics::SPACE_MD))
            .ml(px(metrics::GIFT_ROW_START))
            .mr(px(metrics::GIFT_ROW_END))
            .px(px(metrics::SPACE_MD))
            .rounded(px(metrics::GIFT_BANNER_RADIUS))
            .bg(rgb_color(GIFT_BANNER_WASH).opacity(metrics::GIFT_BANNER_ALPHA))
            .text_size(px(metrics::TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .child(
                div()
                    .flex_none()
                    .size(px(metrics::GIFT_BANNER_ICON))
                    .children(icon.map(|icon| img(icon).size_full())),
            )
            .child(words),
    )
}
