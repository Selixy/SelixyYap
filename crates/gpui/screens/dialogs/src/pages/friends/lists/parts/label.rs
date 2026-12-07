// Le nom d'un ami : son pseudo (avec son style) puis son tag de serveur.

use gpui::{
    Div, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    StatefulInteractiveElement, div, px,
};
use selixyyap_chat::{
    ChatContext,
    people::{Badge, BadgeKind, Name},
};
use selixyyap_core::{application::Cosmetics, chat::Friend};
use selixyyap_gpui_kit::{Tooltip, metrics};

pub(in crate::pages::friends) fn label(
    id: &SharedString,
    friend: &Friend,
    (chat, cosmetics): (&ChatContext, Cosmetics),
) -> Div {
    let name = SharedString::from(
        friend
            .nickname
            .as_deref()
            .unwrap_or(&friend.name)
            .to_owned(),
    );
    let shown = match cosmetics.style(friend.style.as_deref()) {
        Some(style) => Name::new(id.clone(), name, chat.clone())
            .style(Some(style.clone()))
            .into_any_element(),
        None => div().min_w_0().truncate().child(name).into_any_element(),
    };
    let shown = match friend.username.clone() {
        Some(handle) => div()
            .id(SharedString::from(format!("friend-handle-{}", friend.id)))
            .min_w_0()
            .tooltip(Tooltip::text(handle))
            .child(shown)
            .into_any_element(),
        None => shown,
    };
    let tag = cosmetics
        .tag(friend.tag.as_ref())
        .cloned()
        .map(|tag| Badge::new(BadgeKind::Tag(tag), chat.clone()));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(div().flex_none().child(shown))
        .children(tag)
}
