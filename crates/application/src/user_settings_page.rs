use crate::{Application, Effect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserSettingsPage {
    ActivityPrivacy,
}

impl Application {
    pub(crate) fn show_user_settings_page(
        &mut self,
        page: Option<UserSettingsPage>,
    ) -> Vec<Effect> {
        if page.is_some() {
            self.state.activity_about = false;
        }
        self.state.user_settings_page = page;
        vec![]
    }
}
