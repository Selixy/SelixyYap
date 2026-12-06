use super::*;
use selixyyap_discord::privacy::Change;

impl Application {
    pub(super) fn change_privacy(&mut self, change: Change) -> Vec<Effect> {
        if self.state.preview || self.state.discord_user.is_none() {
            return vec![];
        }
        self.state.discord_privacy.apply(&change);
        vec![Effect::Backend(Command::Discord(DiscordCommand::Privacy(
            change,
        )))]
    }

    pub(super) fn privacy_set(&mut self, result: Result<(), String>) {
        if let Err(error) = result {
            if let Some(sent) = &self.discord {
                self.state.discord_privacy = sent.privacy.clone();
            }
            self.state.notice = Some(crate::notice::said("notice.couldn_t_change_your_privacy_settings", &[&error]));
        }
    }
}
