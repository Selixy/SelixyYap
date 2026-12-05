// Un texte court dont les émojis personnalisés se dessinent avec les images du cœur.

use std::rc::Rc;

use gpui::{AnyElement, IntoElement, ObjectFit, ParentElement, SharedString, Styled, StyledImage};
use gpui::{div, img, px};
use selixyyap_chat_core::{ChatContext, Pictures};
use selixyyap_core::chat::emoji_picture_by_id;
use selixyyap_gpui_kit::RichText;

fn picture(pictures: &Pictures, id: &str, side: f32) -> AnyElement {
    let room = div().flex_none().size(px(side));
    match pictures.get(&emoji_picture_by_id(id)) {
        Some(found) => room
            .child(img(found).size_full().object_fit(ObjectFit::Contain))
            .into_any_element(),
        None => room.into_any_element(),
    }
}

pub fn rich(chat: &ChatContext, text: impl Into<SharedString>) -> RichText {
    let pictures = chat.pictures.clone();
    RichText::new(text).custom(Rc::new(move |id, side| picture(&pictures, id, side)))
}
