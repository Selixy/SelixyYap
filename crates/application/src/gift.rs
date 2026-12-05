use super::*;
use selixyyap_model::chat::GiftPreview;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GiftDialog {
    pub code: String,
    pub preview: Option<GiftPreview>,
    pub room: Option<String>,
    pub resolving: bool,
    pub redeemed: bool,
    pub error: Option<String>,
}

impl Application {
    pub(super) fn open_gift_link(&mut self, code: String) -> Vec<Effect> {
        if !self.state.discord_online && !self.state.preview {
            return vec![];
        }
        self.state.gift = Some(GiftDialog {
            code: code.clone(),
            room: self.state.selected.clone(),
            resolving: true,
            ..GiftDialog::default()
        });
        if self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::ResolveGift { code },
        ))]
    }

    pub(super) fn gift_resolved(
        &mut self,
        code: String,
        result: Result<GiftPreview, String>,
    ) -> Vec<Effect> {
        let Some(gift) = self
            .state
            .gift
            .as_mut()
            .filter(|gift| gift.resolving && gift.code == code)
        else {
            return vec![];
        };
        gift.resolving = false;
        match result {
            Ok(preview) => gift.preview = Some(preview),
            Err(error) => gift.error = Some(error),
        }
        vec![]
    }

    pub(super) fn redeem_gift(&mut self) -> Vec<Effect> {
        let Some(gift) = self.state.gift.as_mut() else {
            return vec![];
        };
        if gift.redeemed
            || self.state.preview
            || !gift.preview.as_ref().is_some_and(GiftPreview::redeemable)
            || self.state.redeeming_gifts.contains(&gift.code)
        {
            return vec![];
        }
        gift.error = None;
        self.state.redeeming_gifts.push(gift.code.clone());
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::RedeemGift {
                code: gift.code.clone(),
                room: gift.room.clone(),
            },
        ))]
    }

    pub(super) fn gift_redeemed(
        &mut self,
        code: String,
        result: Result<(), String>,
    ) -> Vec<Effect> {
        let before = self.state.redeeming_gifts.len();
        self.state.redeeming_gifts.retain(|gift| *gift != code);
        if self.state.redeeming_gifts.len() == before {
            return vec![];
        }
        let Some(gift) = self.state.gift.as_mut().filter(|gift| gift.code == code) else {
            return vec![];
        };
        match result {
            Ok(()) => {
                gift.redeemed = true;
                if let Some(preview) = gift.preview.as_mut() {
                    preview.redeemed = true;
                }
            }
            Err(error) => gift.error = Some(error),
        }
        vec![]
    }

    pub(super) fn open_gift_in_browser(&mut self) -> Vec<Effect> {
        match self.state.gift.take() {
            Some(gift) => vec![Effect::OpenPage(format!(
                "https://discord.com/gifts/{}",
                gift.code
            ))],
            None => vec![],
        }
    }
}
