use selixyyap_core::{
    application::{Action, Application},
    selixyyap_discord::client_theme::{ClientTheme, Standard},
    standard_theme,
};
use selixyyap_layout::{Layout, Themes};

use crate::Desk;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSource {
    Discord,
    App,
}

impl ThemeSource {
    pub fn shown(layout: &Layout, app: &Application, themes: &Themes) -> Self {
        if layout.prefs.own_theme == Some(true) {
            Self::App
        } else if app.client_theme().is_some() || themes.chosen_id().starts_with("discord-") {
            Self::Discord
        } else {
            Self::App
        }
    }
}

impl Desk<'_> {
    pub fn own_theme(&mut self, on: bool) {
        if self.layout.prefs.own_theme.unwrap_or(false) != on {
            self.layout.prefs.own_theme = Some(on);
            self.keep("own_theme", on);
        }
    }

    pub fn client_theme(
        &mut self,
        themes: &mut Themes,
        standard: Standard,
        client: Option<ClientTheme>,
    ) {
        self.choose_theme(themes, standard_theme::id(standard));
        self.client
            .dispatch(Action::SetClientTheme { standard, client });
    }
}
