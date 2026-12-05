// Le nom et la présence que la carte du compte montre.

use selixyyap_core::{application::AppState, chat::Presence, i18n::tr};

pub fn account_name(state: &AppState) -> &str {
    let id = state.account.as_deref().unwrap_or(tr("common.preview"));
    state.account_name.as_deref().unwrap_or_else(|| {
        id.strip_prefix('@')
            .and_then(|rest| rest.split_once(':'))
            .map_or(id, |(local, _)| local)
    })
}

pub fn account_presence(state: &AppState) -> Option<Presence> {
    state.account_presence()
}
