use std::rc::Rc;

use gpui::{
    AnyElement, App, Corner, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Pixels, Point, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Menu, Popout, metrics};
use selixyyap_gpui_session::Session;

use super::{
    act::{Folding, events_menu},
    items::{bell, build, person},
};

pub(crate) const MENU_ID: &str = "nav-menu";
const ESCAPE: &str = "escape";

#[derive(Clone)]
pub(crate) struct Opened {
    pub(crate) place: String,
    pub(crate) at: Point<Pixels>,
    pub(crate) header: bool,
    pub(crate) events: bool,
}

pub(crate) fn context_menu(
    session: &Entity<Session>,
    opened: &Opened,
    folding: Option<&Folding>,
    focus: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let dismiss = Rc::new(dismiss);
    let outside = dismiss.clone();
    let mut menu = Menu::new(MENU_ID).on_dismiss(move |window, cx| outside(window, cx));
    if opened.events {
        menu = events_menu(menu, session, &opened.place, cx);
        return popout(menu, opened.at, Corner::TopLeft, focus, dismiss);
    }
    let (menu, shown) = build(menu, session, &opened.place, opened.header, folding, cx);
    let menu = menu.when(opened.header, |menu| {
        menu.w(px(metrics::SERVER_HEADER_MENU_WIDTH))
    });
    if !shown {
        return div().into_any_element();
    }
    popout(menu, opened.at, Corner::TopLeft, focus, dismiss)
}

pub(crate) fn popout(
    menu: Menu,
    at: Point<Pixels>,
    anchor: Corner,
    focus: &FocusHandle,
    dismiss: Rc<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    Popout::new("nav-menu-popout", at)
        .anchor(anchor)
        .bare()
        .child(
            div()
                .track_focus(focus)
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == ESCAPE {
                        cx.stop_propagation();
                        dismiss(window, cx);
                    }
                })
                .child(menu),
        )
        .into_any_element()
}

pub fn person_menu(
    session: &Entity<Session>,
    user: &str,
    at: Point<Pixels>,
    focus: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    anchored(
        session,
        user,
        (at, Corner::TopLeft),
        focus,
        dismiss,
        person,
        cx,
    )
}

pub fn bell_menu(
    session: &Entity<Session>,
    room: &str,
    at: Point<Pixels>,
    focus: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    anchored(
        session,
        room,
        (at, Corner::TopRight),
        focus,
        dismiss,
        bell,
        cx,
    )
}

fn anchored(
    session: &Entity<Session>,
    place: &str,
    (at, corner): (Point<Pixels>, Corner),
    focus: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    assemble: fn(Menu, &Entity<Session>, &str, &App) -> (Menu, bool),
    cx: &App,
) -> AnyElement {
    let dismiss = Rc::new(dismiss);
    let outside = dismiss.clone();
    let menu = Menu::new(MENU_ID).on_dismiss(move |window, cx| outside(window, cx));
    let (menu, shown) = assemble(menu, session, place, cx);
    if !shown {
        return div().into_any_element();
    }
    popout(menu, at, corner, focus, dismiss)
}
