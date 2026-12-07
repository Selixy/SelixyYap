use gpui::{App, Context, Entity, IntoElement, ParentElement, Styled, Window, div, px};
use selixyyap_core::{
    application::{Action, Application, GiftShopInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ModalSize, metrics};
use selixyyap_gpui_session::Session;

use super::{
    banner::banner,
    card::{Tier, card},
};
use crate::common::{Answer, Dialog, Host, Sheet, stack};

pub(crate) struct GiftOffering;

fn cards(session: &Entity<Session>, cx: &App) -> impl IntoElement + use<> {
    let shop = session.read(cx).state().gift_shop.as_ref();
    let row = div()
        .flex()
        .gap(px(metrics::SPACE_MD))
        .ml(px(metrics::GIFT_ROW_START))
        .mr(px(metrics::GIFT_ROW_END));
    match shop.and_then(|shop| shop.offer.as_ref()) {
        None => row.child(stack().child(tr("common.loading"))),
        Some(Err(why)) => row.child(stack().child(why.clone())),
        Some(Ok(offer)) => row
            .child(card(
                session,
                Tier::Nitro,
                &offer.nitro,
                offer.trial_activated,
                cx,
            ))
            .child(card(session, Tier::Basic, &offer.basic, false, cx)),
    }
}

impl Dialog for GiftOffering {
    type Key = bool;

    fn key(app: &Application) -> Option<bool> {
        app.state.gift_shop.is_some().then_some(true)
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::GiftShop(GiftShopInput::Close)),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        Sheet::new("gift-shop")
            .size(ModalSize::Gift)
            .title(tr("gift_shop.send_a_gift"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(cards(session, cx))
                    .children(banner(session, cx)),
            )
    }
}
