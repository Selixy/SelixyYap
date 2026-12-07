// Les amis et les serveurs en commun : trois avatars qui se chevauchent, puis les deux nombres, qui ouvrent le profil à leur onglet.

use gpui::{
    App, Div, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::{ChatEvent, people::Avatar};
use selixyyap_core::{
    chat::{Profile, ProfileFriend},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::people::profile::SheetLook;

const MOST: usize = 3;

fn count(n: usize, (one, many): (&'static str, &'static str)) -> String {
    if n == 1 {
        tr(one).to_owned()
    } else {
        i18n::fill(tr(many), &[&n])
    }
}

fn faces(friends: &[ProfileFriend], look: &SheetLook) -> Div {
    let side = metrics::PROFILE_MUTUAL_FACE;
    let step = metrics::PROFILE_MUTUAL_STEP;
    let shown = friends.iter().take(MOST).enumerate();
    let stack = shown.map(|(index, friend)| {
        let avatar = Avatar::new(
            SharedString::from(format!("mutual-{index}")),
            friend.name.clone(),
            look.chat.clone(),
        )
        .size(side)
        .picture(friend.avatar.as_deref());
        div().absolute().left(px(step * index as f32)).child(avatar)
    });
    let width = side + step * (friends.len().min(MOST) - 1) as f32;
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(side))
        .children(stack)
}

fn section(user: &str, friends: bool, look: &SheetLook, cx: &App) -> Stateful<Div> {
    let chat = look.chat.clone();
    let event = ChatEvent::Mutual {
        user: user.to_owned(),
        friends,
    };
    let text = color(theme(cx).text);
    div()
        .id(if friends {
            "mutual-friends"
        } else {
            "mutual-servers"
        })
        .cursor_pointer()
        .hover(move |style| style.text_color(text).underline())
        .on_click(move |_, window, cx| chat.emit(&event, window, cx))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(metrics::BUTTON_XS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .text_color(color(theme(cx).secondary))
}

fn dot(cx: &App) -> Div {
    div()
        .flex_none()
        .size(px(metrics::PROFILE_MUTUAL_DOT))
        .rounded_full()
        .bg(color(theme(cx).secondary))
}

pub fn mutuals(profile: &Profile, look: &SheetLook, cx: &App) -> Option<Div> {
    if profile.friends.is_empty() && profile.servers.is_empty() {
        return None;
    }
    let friends = (!profile.friends.is_empty()).then(|| {
        let text = count(
            profile.friends.len(),
            (
                "profile.look.one_friend_in_common",
                "profile.look.friends_in_common",
            ),
        );
        section(&profile.id, true, look, cx)
            .child(faces(&profile.friends, look))
            .child(text)
    });
    let servers = (!profile.servers.is_empty()).then(|| {
        let text = count(
            profile.servers.len(),
            (
                "profile.look.one_server_in_common",
                "profile.look.servers_in_common",
            ),
        );
        section(&profile.id, false, look, cx).child(text)
    });
    let both = friends.is_some() && servers.is_some();
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(metrics::SPACE_XXS * 1.5))
            .gap_y(px(metrics::SPACE_XXS / 2.))
            .children(friends)
            .children(both.then(|| dot(cx)))
            .children(servers),
    )
}
