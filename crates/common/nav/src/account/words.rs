// La ligne sous le nom du compte : son statut, son jeu ou sa connexion.

use selixyyap_core::{
    application::AppState,
    chat::{CustomStatus, Playing},
    i18n::tr,
};
use selixyyap_look::one_line;

pub enum AccountLine<'a> {
    Custom(&'a CustomStatus),
    Playing(&'a Playing),
    Words(&'a str),
}

pub fn account_playing(state: &AppState) -> Option<&Playing> {
    state
        .discord_playing
        .as_ref()
        .filter(|_| state.online && !state.preview && state.discord_show_game)
}

pub fn account_line(state: &AppState) -> AccountLine<'_> {
    let live = state.online && !state.preview;
    if state.preview {
        AccountLine::Words(tr("account.local_only"))
    } else if let Some(custom) = state.custom_status.as_ref().filter(|_| live) {
        AccountLine::Custom(custom)
    } else if let Some(playing) = account_playing(state) {
        AccountLine::Playing(playing)
    } else if let Some(status) = &state.account_status {
        AccountLine::Words(status)
    } else if state.online {
        AccountLine::Words(tr("common.online"))
    } else {
        AccountLine::Words(tr("account.offline_sync_paused"))
    }
}

pub fn custom_words(status: &CustomStatus) -> String {
    let text = status.text.trim();
    let emoji = match (&status.emoji, &status.emoji_id) {
        (Some(name), Some(id)) => Some(format!("<:{name}:{id}>")),
        (Some(emoji), None) => Some(emoji.clone()),
        _ => None,
    };
    match emoji {
        Some(emoji) if text.is_empty() => emoji,
        Some(emoji) => one_line(&format!("{emoji} {text}")),
        None => one_line(text),
    }
}
