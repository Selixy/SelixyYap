// L'icône d'un jeu, les joueurs qui y jouent et la parenté de deux activités.

use gpui::{Div, ObjectFit, ParentElement, Styled, StyledImage, div, img, px};
use selixyyap_chat::{ChatContext, people::current_activity};
use selixyyap_core::{
    application::AppState, chat::Friend, selixyyap_discord::activity::Activity,
};

pub(super) fn art(activity: &Activity, (side, radius): (f32, f32), chat: &ChatContext) -> Div {
    let picture = activity
        .large_image
        .as_deref()
        .and_then(|url| chat.pictures.get(url));
    div()
        .flex_none()
        .size(px(side))
        .rounded(px(radius))
        .overflow_hidden()
        .children(picture.map(|picture| img(picture).size_full().object_fit(ObjectFit::Cover)))
}

pub(super) fn players(friend: &Friend, state: &AppState) -> usize {
    let game = current_activity(friend);
    state
        .friends
        .iter()
        .filter(|other| current_activity(other).zip(game).is_some_and(same))
        .count()
}

fn same((one, other): (&Activity, &Activity)) -> bool {
    one.application_id == other.application_id && one.name == other.name
}
