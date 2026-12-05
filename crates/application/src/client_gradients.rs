use selixyyap_discord::client_theme::ClientTheme;
use selixyyap_theme::gradient::{self, Campaign, Gradient, VICE_CITY};

use super::Application;

impl Application {
    pub fn vice_city(&self) -> Campaign {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        gradient::vice_city(now, !self.client_themes_locked())
    }

    pub fn client_gradient(&self, dark: bool) -> Option<Gradient> {
        self.client_theme()
            .and_then(|client| gradient::of_scheme(&client, dark))
    }

    pub fn previewing_client_theme(&self) -> bool {
        match &self.state.client_theme_shown {
            Some(Some(ClientTheme::Preset(id))) => self.gradient_locked(*id),
            Some(Some(ClientTheme::Custom(_))) => self.client_themes_locked(),
            _ => false,
        }
    }

    pub fn gradient_locked(&self, id: u32) -> bool {
        self.client_themes_locked() || (id == VICE_CITY && self.vice_city() == Campaign::Locked)
    }
}
