use super::*;

impl Application {
    pub(super) fn check_accounts(&mut self) -> Vec<Effect> {
        if self.state.account.is_some() || self.state.preview {
            return vec![];
        }
        for account in &self.state.discord_accounts {
            self.state
                .discord_logins
                .insert(account.id.clone(), chat::AccountLogin::Checking);
        }
        vec![Effect::SavedAccounts(chat::SavedAccountsCommand::Check)]
    }

    pub(super) fn account_checked(&mut self, id: String, valid: bool) {
        let login = match valid {
            true => chat::AccountLogin::Valid,
            false => chat::AccountLogin::Invalid,
        };
        self.state.discord_logins.insert(id, login);
    }
}
