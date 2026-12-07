use selixyyap_model::{
    boost::BoostOffer,
    chat::{Command, DiscordCommand},
};

use crate::{Application, Effect};

impl Application {
    pub(crate) fn read_boost_offer(&mut self) -> Vec<Effect> {
        let Some(settings) = &mut self.state.server_settings else {
            return Vec::new();
        };
        settings.boost_offer = None;
        vec![Effect::Backend(Command::Discord(DiscordCommand::BoostOffer))]
    }

    pub(crate) fn boost_offer_loaded(&mut self, result: Result<BoostOffer, String>) {
        if let Some(settings) = &mut self.state.server_settings {
            settings.boost_offer = Some(result);
        }
    }
}
