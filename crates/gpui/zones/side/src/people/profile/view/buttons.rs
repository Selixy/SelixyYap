// Les deux ronds de la bannière du panneau : l'état d'amitié et le menu « Plus ».

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, ClickEvent, Div, Entity, InteractiveElement, ParentElement, Pixels, Point, Stateful,
    StatefulInteractiveElement, Styled, Window, black, canvas, div, point, px, white,
};
use selixyyap_chat::{ChatContext, ChatEvent, ProfileMenu};
use selixyyap_core::{
    application::{Action, AppState, ProfileView, Relation},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, metrics};
use selixyyap_gpui_session::Session;

const MENU_GAP: f32 = metrics::SPACE_XS;

type Corner = Rc<Cell<Point<Pixels>>>;

enum Press {
    Befriend,
    Menu(ProfileMenu),
}

fn round(id: &'static str, icon: Icon, label: String, corner: &Corner) -> Stateful<Div> {
    let measured = corner.clone();
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::PROFILE_ROUND_BUTTON))
        .rounded_full()
        .bg(black().opacity(metrics::PROFILE_BUTTON_DIM))
        .child(
            canvas(
                move |bounds, _, _| measured.set(bounds.origin),
                |_, (), _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(white()))
        .tooltip(Tooltip::text(label))
}

fn friendship(relation: Relation) -> Option<(Icon, String, Press)> {
    match relation {
        Relation::Friend => Some((
            Icon::UserCheck,
            tr("profile.look.friend").to_owned(),
            Press::Menu(ProfileMenu::Friend),
        )),
        Relation::Stranger => Some((
            Icon::UserPlus,
            tr("profile.look.add_friend").to_owned(),
            Press::Befriend,
        )),
        Relation::Incoming => Some((
            Icon::UserCheck,
            tr("profile.look.accept_friend_request").to_owned(),
            Press::Befriend,
        )),
        Relation::Outgoing => Some((
            Icon::UserCheck,
            tr("profile.look.friend_request_sent").to_owned(),
            Press::Menu(ProfileMenu::Request),
        )),
        Relation::Me | Relation::Bot => None,
    }
}

fn open_menu(
    chat: &ChatContext,
    corner: &Corner,
    user: &str,
    menu: ProfileMenu,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let (chat, corner, user) = (chat.clone(), corner.clone(), user.to_owned());
    move |_, window, cx| {
        let at = corner.get();
        let event = ChatEvent::ProfileMenu {
            user: user.clone(),
            menu,
            corner: point(at.x - px(MENU_GAP), at.y),
        };
        chat.emit(&event, window, cx);
    }
}

fn friend_button(
    session: &Entity<Session>,
    chat: &ChatContext,
    user: &str,
    relation: Relation,
) -> Option<Stateful<Div>> {
    let (icon, label, press) = friendship(relation)?;
    let corner = Corner::default();
    let button = round("profile-friend", icon, label, &corner).cursor_pointer();
    Some(match press {
        Press::Befriend => {
            let (session, user) = (session.clone(), user.to_owned());
            button.on_click(move |_, _, cx: &mut App| {
                let action = Action::Befriend(user.clone());
                session.update(cx, |session, cx| session.dispatch(action, cx));
            })
        }
        Press::Menu(menu) => button.on_click(open_menu(chat, &corner, user, menu)),
    })
}

pub fn banner_buttons(
    session: &Entity<Session>,
    chat: &ChatContext,
    view: &ProfileView,
    state: &AppState,
) -> Div {
    let user = view.profile.id.as_str();
    let more = Corner::default();
    let more_button = round(
        "profile-more",
        Icon::Ellipsis,
        tr("common.more").to_owned(),
        &more,
    )
    .cursor_pointer()
    .on_click(open_menu(chat, &more, user, ProfileMenu::More));
    div()
        .absolute()
        .top(px(metrics::PROFILE_BANNER_BUTTON_INSET))
        .right(px(metrics::PROFILE_BANNER_BUTTON_INSET))
        .flex()
        .gap(px(metrics::SPACE_XS))
        .children(friend_button(session, chat, user, state.relation(user)))
        .child(more_button)
}
