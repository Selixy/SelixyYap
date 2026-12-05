use selixyyap_core::application::AppState;

pub fn signed_in(state: &AppState) -> bool {
    state.preview || state.account.is_some()
}
