// La carte d'un ami dans la colonne « En ligne » : lui et son activité, puis le jeu.

use gpui::{App, IntoElement, SharedString};
use selixyyap_chat::ChatContext;
use selixyyap_core::{application::AppState, chat::Friend, selixyyap_discord::activity::Activity};
use selixyyap_gpui_kit::Card;

mod art;
mod game;
mod head;

pub(super) fn card(
    (friend, activity): (&Friend, &Activity),
    (state, chat): (&AppState, &ChatContext),
    cx: &App,
) -> impl IntoElement {
    Card::new(SharedString::from(format!("active-{}", friend.id)))
        .head(head::head(friend, activity, (state, chat), cx))
        .section(game::game(friend, activity, (state, chat), cx))
}
