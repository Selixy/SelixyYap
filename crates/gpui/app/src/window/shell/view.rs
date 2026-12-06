use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window};
use selixyyap_gpui_kit::{Level, color, ground, interface_font, theme};
use selixyyap_gpui_session::Session;
use selixyyap_gpui_signin::{Notices, SignIn};

use super::{account::Screen, theme::Followed};
use crate::{
    system::{closing, follow_bounds},
    window::{
        connecting::Connecting,
        frame::{TitleBar, resize_edges},
    },
};

pub struct Shell {
    pub(super) session: Entity<Session>,
    title: Entity<TitleBar>,
    notices: Entity<Notices>,
    connecting: Entity<Connecting>,
    pub(super) screen: Screen,
    pub(super) followed: Option<Followed>,
    pub(super) adding: Option<Entity<SignIn>>,
}

impl Shell {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, |shell, _, window, cx| {
            shell.follow_account(window, cx);
        })
        .detach();
        cx.observe(&session, |shell, _, cx| shell.follow_theme(cx))
            .detach();
        cx.observe_window_activation(window, Self::follow_focus)
            .detach();
        cx.observe_window_bounds(window, |shell, window, cx| {
            follow_bounds(&shell.session, window, cx);
        })
        .detach();
        window.on_window_should_close(cx, |_, cx| {
            closing(cx);
            true
        });
        let screen = Screen::of(&session, window, cx);
        let mut shell = Self {
            title: cx.new(|cx| TitleBar::new(session.clone(), window, cx)),
            notices: cx.new(|cx| Notices::new(session.clone(), window, cx)),
            connecting: cx.new(|cx| Connecting::new(session.clone(), window, cx)),
            session,
            screen,
            followed: None,
            adding: None,
        };
        shell.follow_theme(cx);
        shell.follow_focus(window, cx);
        shell
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let colors = theme(cx);
        let root = ground(cx, Level::Higher, colors.sidebar)
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .font_family(interface_font(cx))
            .text_color(color(colors.text))
            .child(self.title.clone());
        let root = match (&self.screen, &self.adding) {
            (Screen::SignedOut(signin), _) => root.child(signin.clone()),
            (Screen::SignedIn(_), Some(adding)) => root.child(adding.clone()),
            (Screen::SignedIn(workspace), None) => root
                .child(workspace.body(self.notices.clone().into(), cx))
                .children(workspace.overlays())
                .child(self.connecting.clone()),
        };
        root.children(resize_edges(window))
    }
}
