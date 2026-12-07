use gpui::{App, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::people::{Avatar, Badge, BadgeKind, FriendLine, Name, Status, friend_line};
use selixyyap_core::{
    application::Cosmetics,
    chat::{Friend, Profile, ProfileFriend},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{Known, row::row};
use crate::overlay::card::tabs::stuff::empty;

fn presence<'a>(id: &str, friends: &'a [Friend]) -> (Option<&'a Friend>, Status) {
    let known = friends.iter().find(|friend| friend.id == id);
    let status = known
        .and_then(|friend| friend.presence)
        .map_or(Status::Offline, Status::from);
    (known, status)
}

fn person(index: usize, friend: &ProfileFriend, known: Known<'_>, cx: &App) -> Div {
    let (chat, cosmetics, friends, voices) = known;
    let voice = voices.get(&friend.id);
    let (known, status) = presence(&friend.id, friends);
    let decoration = known.and_then(|known| known.decoration.as_deref());
    let face = Avatar::new(("friend", index), friend.name.clone(), chat.clone())
        .size(metrics::AVATAR)
        .picture(friend.avatar.as_deref())
        .decoration(cosmetics.decoration(decoration))
        .status(Some(status));
    let style = cosmetics.style(known.and_then(|known| known.style.as_deref()));
    let id = SharedString::from(format!("mutual-friend-{}", friend.id));
    let name = Name::new(id, friend.name.clone(), chat.clone())
        .style(style.cloned())
        .weight(gpui::FontWeight::MEDIUM);
    let tag = cosmetics
        .tag(known.and_then(|known| known.tag.as_ref()))
        .cloned()
        .map(|tag| Badge::new(BadgeKind::Tag(tag), chat.clone()));
    let name = div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .child(div().flex_none().child(name))
        .children(tag);
    let under = known
        .and_then(|known| {
            let line = FriendLine {
                voice,
                presence: false,
            };
            friend_line(known, line, cx)
        })
        .map(|line| {
            line.h(px(metrics::TINY_LINE_HEIGHT))
                .text_size(px(metrics::TIME_TEXT_SIZE))
        });
    row(face.into_any_element(), name.into_any_element(), under)
}

pub fn friends(profile: &Profile, look: Known<'_>, cx: &App) -> Div {
    if profile.friends.is_empty() {
        return empty(tr("profile.look.no_mutual_friends"), cx);
    }
    let rows = profile
        .friends
        .iter()
        .enumerate()
        .map(|(index, friend)| person(index, friend, look, cx));
    div()
        .flex()
        .flex_col()
        .pt(px(metrics::PROFILE_MUTUAL_FRIENDS_TOP))
        .gap(px(metrics::PROFILE_MUTUAL_ROW_GAP))
        .children(rows)
}

#[cfg(test)]
mod tests {
    use selixyyap_chat::people::Status;
    use selixyyap_core::chat::{Friend, Presence};

    use super::presence;

    #[test]
    fn a_mutual_friend_wears_the_presence_the_friend_list_knows() {
        let friends = [Friend {
            id: "1".to_owned(),
            name: String::new(),
            username: None,
            nickname: None,
            avatar: None,
            decoration: None,
            presence: Some(Presence::DoNotDisturb),
            activity: None,
            activities: Default::default(),
            since: None,
            style: None,
            tag: None,
        }];
        assert_eq!(presence("1", &friends).1, Status::Busy);
        assert_eq!(presence("2", &friends).1, Status::Offline);
    }
}
