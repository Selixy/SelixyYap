use selixyyap_discord::client_theme::{ClientTheme, Standard};

use super::{AppState, Application, Command, DiscordCommand, Effect};

const NITRO: u8 = 2;

impl Application {
    pub(super) fn set_client_theme(
        &mut self,
        standard: Standard,
        client: Option<ClientTheme>,
    ) -> Vec<Effect> {
        if self.state.preview || self.state.discord_user.is_none() {
            return vec![];
        }
        self.state.client_theme_shown = Some(client.clone());
        self.state.discord_standard_theme = Some(standard);
        self.state.discord_standard_pending = Some(standard);
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SetClientTheme { standard, client },
        ))]
    }

    pub fn client_themes_locked(&self) -> bool {
        self.discord
            .as_ref()
            .and_then(|snapshot| snapshot.account.as_ref())
            .is_some_and(|account| account.premium_type != NITRO)
    }

    pub fn discord_standard_theme(&self) -> Option<Standard> {
        self.state.discord_standard_theme
    }

    pub fn client_theme(&self) -> Option<ClientTheme> {
        if let Some(shown) = &self.state.client_theme_shown {
            return shown.clone();
        }
        self.discord
            .as_ref()
            .and_then(|snapshot| snapshot.account.as_ref())
            .and_then(|account| account.client_theme.clone())
    }
}

impl AppState {
    pub(super) fn follow_client_theme(
        &mut self,
        standard: Option<Standard>,
        theme: Option<&ClientTheme>,
    ) {
        match self.discord_standard_pending {
            Some(pending) if standard != Some(pending) => {}
            _ => {
                self.discord_standard_theme = standard;
                self.discord_standard_pending = None;
            }
        }
        if self
            .client_theme_shown
            .as_ref()
            .is_some_and(|shown| shown.as_ref() == theme)
        {
            self.client_theme_shown = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_theme_just_chosen_stands_until_the_account_says_it() {
        let mut state = AppState {
            discord_standard_theme: Some(Standard::Ash),
            discord_standard_pending: Some(Standard::Onyx),
            ..AppState::default()
        };
        state.follow_client_theme(Some(Standard::Ash), None);
        assert_eq!(state.discord_standard_theme, Some(Standard::Ash));
        assert_eq!(state.discord_standard_pending, Some(Standard::Onyx));
        state.follow_client_theme(Some(Standard::Onyx), None);
        assert_eq!(state.discord_standard_theme, Some(Standard::Onyx));
        assert_eq!(state.discord_standard_pending, None);
    }

    #[test]
    fn a_theme_shown_ends_once_the_account_says_the_same() {
        let mut state = AppState {
            client_theme_shown: Some(Some(ClientTheme::Preset(9))),
            ..AppState::default()
        };
        state.follow_client_theme(Some(Standard::Dark), Some(&ClientTheme::Preset(3)));
        assert!(state.client_theme_shown.is_some(), "an older answer");
        assert_eq!(state.discord_standard_theme, Some(Standard::Dark));
        state.follow_client_theme(Some(Standard::Dark), Some(&ClientTheme::Preset(9)));
        assert!(state.client_theme_shown.is_none());
    }
}
