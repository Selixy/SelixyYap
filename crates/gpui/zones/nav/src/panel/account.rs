use gpui::SharedString;
use selixyyap_chat::people::Status;
use selixyyap_core::application::AppState;
use selixyyap_nav::{AccountLine, account_line, account_name, account_presence, custom_words};

pub(super) struct Account {
    pub(super) name: SharedString,
    pub(super) words: SharedString,
    pub(super) handle: Option<SharedString>,
    pub(super) status: Option<Status>,
}

fn words(state: &AppState) -> String {
    match account_line(state) {
        AccountLine::Custom(status) => custom_words(status),
        AccountLine::Playing(playing) => playing.name.clone(),
        AccountLine::Words(words) => words.to_owned(),
    }
}

pub(super) fn account(state: &AppState) -> Account {
    Account {
        name: account_name(state).to_owned().into(),
        words: words(state).into(),
        handle: state
            .account_profile
            .as_ref()
            .map(|profile| profile.handle.as_str())
            .filter(|handle| !handle.is_empty())
            .map(|handle| handle.to_owned().into()),
        status: account_presence(state).map(Status::from),
    }
}
