pub use selixyyap_discord::accounts::MAX_ACCOUNTS;

use super::*;

impl Application {
    pub(super) fn linked(&mut self) -> Vec<Effect> {
        self.state.discord_linked = true;
        if std::mem::take(&mut self.state.adding_account) {
            return vec![Effect::Backend(Command::Discord(
                DiscordCommand::SwitchAccount(None),
            ))];
        }
        if self.state.account.is_some() {
            vec![Effect::Backend(Command::Discord(DiscordCommand::Start))]
        } else {
            self.start(chat::Start::Restore)
        }
    }

    pub(super) fn add_account(&mut self, adding: bool) -> Vec<Effect> {
        let room = self.state.discord_accounts.len() < MAX_ACCOUNTS;
        if adding && (!room || !self.state.discord_linked || self.state.preview) {
            return vec![];
        }
        self.state.adding_account = adding;
        self.state.manage_accounts = false;
        self.state.discord_sign_in = sign_in::DiscordSignIn::default();
        match self.state.discord_link.take() {
            Some(_) => vec![Effect::StopDiscordLink],
            None => vec![],
        }
    }

    pub(super) fn switch_account(&mut self, id: String) -> Vec<Effect> {
        let known = self.state.discord_accounts.iter().any(|account| account.id == id);
        if !known || self.state.discord_active.as_ref() == Some(&id) {
            return vec![];
        }
        self.state.manage_accounts = false;
        self.state.discord_active = Some(id.clone());
        if self.state.account.is_none() {
            return self.start(chat::Start::Switch(id));
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SwitchAccount(Some(id)),
        ))]
    }

    pub(super) fn forget_account(&mut self, id: String) -> Vec<Effect> {
        if self.state.discord_active.as_ref() == Some(&id) {
            return self.dispatch(Action::UnlinkDiscord);
        }
        if !self.state.discord_accounts.iter().any(|account| account.id == id) {
            return vec![];
        }
        if self.state.account.is_none() {
            return vec![Effect::SavedAccounts(chat::SavedAccountsCommand::Forget(
                id,
            ))];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::ForgetAccount(id),
        ))]
    }

    pub(super) fn name_account(&mut self) -> Vec<Effect> {
        let (Some(name), Some(active)) = (&self.state.account_username, &self.state.discord_active)
        else {
            return vec![];
        };
        if self.state.discord_user.as_ref() != Some(active) {
            return vec![];
        }
        let avatar = self.state.account_avatar.clone().filter(|avatar| !avatar.is_empty());
        let Some(saved) = self
            .state
            .discord_accounts
            .iter_mut()
            .find(|account| &account.id == active)
        else {
            return vec![];
        };
        if saved.name == *name && saved.avatar == avatar {
            return vec![];
        }
        saved.name.clone_from(name);
        saved.avatar.clone_from(&avatar);
        vec![Effect::Backend(Command::Discord(DiscordCommand::NameAccount {
            name: name.clone(),
            avatar,
        }))]
    }
}
