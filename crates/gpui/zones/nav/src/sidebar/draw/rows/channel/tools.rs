use gpui::{App, Div, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{application::MenuChoice, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use crate::{common::perform, sidebar::draw::rows::Hands};

fn tool(
    id: SharedString,
    icon: Icon,
    tip: &'static str,
    choice: MenuChoice,
    place: &str,
    hands: &Hands,
) -> IconButton {
    let (session, place) = (hands.session.clone(), place.to_owned());
    IconButton::new(id, icon)
        .size(ButtonSize::Xs)
        .plain()
        .tooltip(tr(tip))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            perform(&session, &place, choice, cx);
        })
}

pub(super) fn channel_tools(place: &str, hands: &Hands, cx: &App) -> Option<Div> {
    let choices = hands.session.read(cx).app().menu_choices(place);
    let chat = choices.contains(&MenuChoice::OpenChat).then(|| {
        let id = SharedString::from(format!("channel-chat-{place}"));
        tool(
            id,
            Icon::MessageCircle,
            "place_menus.open_chat",
            MenuChoice::OpenChat,
            place,
            hands,
        )
    });
    let invite = choices.contains(&MenuChoice::Invite).then(|| {
        let id = SharedString::from(format!("channel-invite-{place}"));
        tool(
            id,
            Icon::UserPlus,
            "place_menus.invite_to_channel",
            MenuChoice::Invite,
            place,
            hands,
        )
    });
    let edit = choices.contains(&MenuChoice::EditChannel).then(|| {
        let id = SharedString::from(format!("channel-edit-{place}"));
        tool(
            id,
            Icon::Settings,
            "place_menus.edit_channel",
            MenuChoice::EditChannel,
            place,
            hands,
        )
    });
    if chat.is_none() && invite.is_none() && edit.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .children(chat)
            .children(invite)
            .children(edit),
    )
}
