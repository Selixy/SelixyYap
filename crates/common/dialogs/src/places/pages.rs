use selixyyap_core::{
    application::{Action, AppState, DmScreen, Navigation},
    contacts::Account,
    network::Network,
};

pub const CONTEXT_MENU: &str = "ContextMenu";

pub fn dm_screen(state: &AppState) -> Option<DmScreen> {
    (state.navigation == Navigation::DirectMessages && state.selected.is_none())
        .then_some(state.dm_screen)
        .flatten()
}

pub fn account_chat(account: &Account) -> Action {
    if account.network == Network::Discord {
        Action::MessagePerson(account.id.clone())
    } else {
        Action::Open(account.id.clone())
    }
}
