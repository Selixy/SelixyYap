use gpui::{AnyElement, ClickEvent, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::ServerSettings, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, Modal, ModalSize, metrics};

use super::{
    amounts::{counter, subtotal},
    plan::{discount, steps, unused},
};
use crate::common::{Ui, boosts_page, note, stack};

fn buttons(ui: Ui<'_>, server: &str, count: usize) -> Div {
    let url = boosts_page(server);
    let close = ui.handle.act(|screen, _, cx| {
        screen.local.checkout = None;
        cx.notify();
    });
    div()
        .flex()
        .justify_end()
        .gap(px(metrics::SPACE_XS))
        .mt(px(metrics::SPACE_MD))
        .mb(px(-metrics::SPACE_XS))
        .child(
            Button::new("checkout-cancel", tr("common.cancel"))
                .kind(ButtonKind::Secondary)
                .min_w(px(metrics::CHECKOUT_CANCEL_WIDTH))
                .on_click(close),
        )
        .child(
            Button::new("checkout-continue", tr("server_settings.checkout.continue"))
                .disabled(count == 0)
                .on_click(move |_, _, cx| cx.open_url(&url)),
        )
}

fn body(ui: Ui<'_>, core: &ServerSettings, count: usize) -> Div {
    let content = stack().gap(px(metrics::SPACE_MD)).child(steps(ui));
    match &core.boost_offer {
        None => content.child(note(ui, tr("common.loading"))),
        Some(Err(why)) => content.child(note(ui, why.clone())),
        Some(Ok(offer)) => content
            .children(unused(ui, offer.unused))
            .child(counter(ui, offer, count))
            .children(discount(ui, offer.nitro))
            .child(subtotal(ui, offer, count)),
    }
}

pub(crate) fn checkout_dialog(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    let count = ui.screen.local.checkout?;
    let dismiss = ui.handle.act(|screen, _, cx| {
        screen.local.checkout = None;
        cx.notify();
    });
    let modal = Modal::new("boost-checkout")
        .size(ModalSize::Form)
        .action_bar()
        .title(tr("server_settings.checkout.title"))
        .on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx))
        .child(body(ui, core, count).child(buttons(ui, &core.server, count)));
    Some(modal.into_any_element())
}
