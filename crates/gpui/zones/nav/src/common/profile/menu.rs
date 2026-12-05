use std::rc::Rc;

use gpui::{
    AnyElement, App, Corner, Entity, FocusHandle, IntoElement, Pixels, Point, SharedString, Window,
    div,
};
use selixyyap_chat::ProfileMenu;
use selixyyap_core::application::MenuChoice;
use selixyyap_gpui_kit::{Menu, MenuItem};
use selixyyap_gpui_session::Session;

use crate::common::{Scope, label, perform, person, popout};

const PROFILE_MENU_ID: &str = "profile-menu";

pub fn profile_menu(
    session: &Entity<Session>,
    user: &str,
    menu: ProfileMenu,
    corner: Point<Pixels>,
    focus: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let dismiss = Rc::new(dismiss);
    let outside = dismiss.clone();
    let built = Menu::new(PROFILE_MENU_ID).on_dismiss(move |window, cx| outside(window, cx));
    let (built, shown) = match menu {
        ProfileMenu::Friend => single(built, session, user, MenuChoice::Unfriend),
        ProfileMenu::Request => single(built, session, user, MenuChoice::CancelFriendRequest),
        ProfileMenu::More => person(built, session, user, cx),
    };
    if !shown {
        return div().into_any_element();
    }
    popout(built, corner, Corner::TopRight, focus, dismiss)
}

fn single(menu: Menu, session: &Entity<Session>, user: &str, choice: MenuChoice) -> (Menu, bool) {
    let Some(words) = label(choice, Scope::Person) else {
        return (menu, false);
    };
    let (session, user) = (session.clone(), user.to_owned());
    let id = SharedString::from(format!("single-{choice:?}"));
    let item = MenuItem::new(id, SharedString::from(words))
        .on_click(move |_, _, cx| perform(&session, &user, choice, cx));
    (menu.item(item), true)
}
