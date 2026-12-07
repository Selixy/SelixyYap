use selixyyap_model::{
    chat::{Command, DiscordCommand},
    gift::GiftOffer,
};

use crate::{Application, Effect, network_link};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GiftShop {
    pub room: String,
    pub offer: Option<Result<GiftOffer, String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiftShopInput {
    Open,
    Choose,
    Close,
}

impl Application {
    pub(crate) fn gift_shop_input(&mut self, input: GiftShopInput) -> Vec<Effect> {
        match input {
            GiftShopInput::Open => self.open_gift_shop(),
            GiftShopInput::Choose => self
                .state
                .gift_shop
                .take()
                .map(|shop| Effect::OpenPage(network_link(&shop.room)))
                .into_iter()
                .collect(),
            GiftShopInput::Close => {
                self.state.gift_shop = None;
                Vec::new()
            }
        }
    }

    fn open_gift_shop(&mut self) -> Vec<Effect> {
        let Some(room) = self.state.selected.clone() else {
            return Vec::new();
        };
        self.state.gift_shop = Some(GiftShop { room, offer: None });
        vec![Effect::Backend(Command::Discord(DiscordCommand::GiftOffer))]
    }

    pub(crate) fn gift_offer_loaded(&mut self, result: Result<GiftOffer, String>) {
        if let Some(shop) = &mut self.state.gift_shop {
            shop.offer = Some(result);
        }
    }
}
