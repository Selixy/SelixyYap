use crate::root::ServerSettings;

impl ServerSettings {
    pub(crate) fn toggle_checked(&mut self, user: &str) {
        if !self.local.checked.remove(user) {
            self.local.checked.insert(user.to_owned());
        }
    }

    pub(crate) fn set_checked(&mut self, users: &[String], on: bool) {
        for user in users {
            if on {
                self.local.checked.insert(user.clone());
            } else {
                self.local.checked.remove(user);
            }
        }
    }
}
