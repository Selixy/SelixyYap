// Le bouton « plus » d'un ami et son menu : appel vidéo, appel vocal, retirer l'ami ;
// le clic droit sur la ligne ouvre le menu d'une personne.

use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, Context, ElementId, Entity, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, SharedString, div,
};
use selixyyap_core::{
    application::{Action, PersonAsk},
    i18n::tr,
};
use selixyyap_dialogs::CONTEXT_MENU;
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, Popout};
use selixyyap_gpui_nav::person_menu;
use selixyyap_gpui_session::Session;

use super::row::round;
use crate::pages::friends::Friends;

const MENU_ID: &str = "friend-menu";

type Make = Rc<dyn Fn() -> Action>;

#[derive(Clone)]
pub(in crate::pages::friends) struct Opened {
    pub(in crate::pages::friends) user: String,
    pub(in crate::pages::friends) at: Point<Pixels>,
    pub(in crate::pages::friends) context: bool,
}

pub(in crate::pages::friends) fn more(
    index: usize,
    user: &str,
    open: bool,
    cx: &Context<'_, Friends>,
) -> impl IntoElement + use<> {
    let user = user.to_owned();
    round(
        ElementId::from(("friend-more", index)),
        Icon::EllipsisVertical,
        (!open).then_some(tr("common.more")),
        cx,
    )
    .on_click(cx.listener(move |friends, event: &ClickEvent, _, cx| {
        friends.menu = Some(Opened {
            user: user.clone(),
            at: event.position(),
            context: false,
        });
        cx.notify();
    }))
}

pub(in crate::pages::friends) fn on_right(
    user: &str,
    row: impl IntoElement,
    cx: &Context<'_, Friends>,
) -> AnyElement {
    let user = user.to_owned();
    let open = cx.listener(move |friends, event: &MouseDownEvent, window, cx| {
        friends.menu = Some(Opened {
            user: user.clone(),
            at: event.position,
            context: true,
        });
        window.focus(&friends.focus);
        cx.notify();
    });
    div()
        .on_mouse_down(MouseButton::Right, open)
        .child(row)
        .into_any_element()
}

fn entry(
    session: &Entity<Session>,
    (name, label): (&'static str, &'static str),
    action: Option<Make>,
) -> MenuItem {
    let session = session.clone();
    let id = SharedString::from(format!("{MENU_ID}-{name}"));
    let item = MenuItem::new(id, label).disabled(action.is_none());
    match action {
        Some(action) => item.on_click(move |_, _, cx| {
            session.update(cx, |session, cx| session.dispatch(action(), cx));
        }),
        None => item,
    }
}

pub(in crate::pages::friends) fn friend_menu(
    friends: &Friends,
    cx: &mut Context<'_, Friends>,
) -> Option<AnyElement> {
    let opened = friends.menu.clone()?;
    let user = opened.user;
    let asked = user.clone();
    let room = friends
        .session
        .read(cx)
        .state()
        .rooms
        .iter()
        .find(|room| room.direct && room.person.as_deref() == Some(user.as_str()))
        .map(|room| room.id.clone());
    let video = room.map(|room| -> Make { Rc::new(move || Action::StartVideoCall(room.clone())) });
    let caller = user.clone();
    let voice: Option<Make> = Some(Rc::new(move || Action::CallPerson(caller.clone())));
    let remove: Option<Make> = Some(Rc::new(move || Action::AskPerson {
        user: user.clone(),
        ask: PersonAsk::Unfriend,
        location: CONTEXT_MENU,
    }));
    let this = cx.entity();
    let close = move |_: &mut gpui::Window, cx: &mut gpui::App| {
        this.update(cx, |friends, cx| {
            friends.menu = None;
            cx.notify();
        });
    };
    let session = &friends.session;
    if opened.context {
        let menu = person_menu(session, &asked, opened.at, &friends.focus, close, cx);
        return Some(menu);
    }
    let menu = Menu::new(MENU_ID)
        .on_dismiss(close)
        .item(entry(
            session,
            ("video", tr("header.start_video_call")),
            video,
        ))
        .item(entry(
            session,
            ("voice", tr("header.start_voice_call")),
            voice,
        ))
        .item(entry(session, ("remove", tr("common.remove_friend")), remove).danger());
    Some(
        Popout::new("friend-menu-popout", opened.at)
            .bare()
            .child(menu)
            .into_any_element(),
    )
}
