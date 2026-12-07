use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_core::{boost::BoostOffer, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, border_subtle, color, metrics};

use super::money::per_period;
use crate::common::{Ui, note, stack};

fn step(ui: Ui<'_>, id: &'static str, icon: Icon, to: usize) -> IconButton {
    let change = ui.handle.act(move |screen, _, cx| {
        screen.local.checkout = Some(to);
        cx.notify();
    });
    IconButton::new(id, icon)
        .secondary()
        .size(ButtonSize::Md)
        .glyph_size(metrics::ICON_MEDIUM)
        .on_click(change)
}

pub(super) fn counter(ui: Ui<'_>, offer: &BoostOffer, count: usize) -> Div {
    let value = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::CHECKOUT_STEP))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(border_subtle(ui.cx)))
        .bg(ui.ink(|theme| theme.chat))
        .child(count.to_string());
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .pb(px(metrics::SPACE_XS))
        .child(step(ui, "boost-less", Icon::Minus, count.saturating_sub(1)).disabled(count == 0))
        .child(value)
        .child(step(ui, "boost-more", Icon::Plus, count + 1))
        .child(
            div()
                .pl(px(metrics::SPACE_SM))
                .w(px(metrics::CHECKOUT_LABEL_WIDTH))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .child(tr("server_settings.checkout.boosts")),
        )
        .child(
            div()
                .flex_1()
                .text_right()
                .text_color(ui.ink(|theme| theme.secondary))
                .child(per_period(offer, 1, true)),
        )
}

pub(super) fn subtotal(ui: Ui<'_>, offer: &BoostOffer, count: usize) -> Div {
    let line = div()
        .flex()
        .justify_between()
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .line_height(px(metrics::TITLE_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("server_settings.checkout.subtotal"))
        .child(per_period(offer, count as u64, false));
    stack().gap(px(metrics::SPACE_SM)).child(line).child(
        note(ui, tr("server_settings.checkout.recurring"))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::FOOTNOTE_LINE_HEIGHT)),
    )
}
