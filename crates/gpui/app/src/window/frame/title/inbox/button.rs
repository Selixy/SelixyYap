use gpui::{
    AnyElement, App, Corner, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Styled, div, point, prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, Popout, metrics};
use selixyyap_gpui_session::Session;

use super::panel::panel;

fn send(session: &Entity<Session>, action: Action, cx: &mut App) {
    session.update(cx, |session, cx| session.dispatch(action, cx));
}

fn popout(session: &Entity<Session>, room: Pixels, cx: &App) -> Option<AnyElement> {
    let content = panel(session, room * metrics::POPOUT_HEIGHT_SHARE, cx)?;
    let closing = session.clone();
    let surface = Popout::new("inbox-popout", point(px(0.0), px(metrics::INBOX_DROP)))
        .local()
        .anchor(Corner::TopRight)
        .on_dismiss(move |_, cx| send(&closing, Action::CloseInbox, cx))
        .child(content);
    Some(
        div()
            .absolute()
            .top_full()
            .right(px(metrics::SPACE_XXS))
            .child(surface)
            .into_any_element(),
    )
}

pub(in crate::window::frame::title) fn inbox_button(
    session: &Entity<Session>,
    room: Pixels,
    cx: &App,
) -> impl IntoElement {
    let open = session.read(cx).state().inbox.is_some();
    let toggling = session.clone();
    div()
        .relative()
        .flex()
        .flex_none()
        .px(px(metrics::SPACE_XXS))
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            cx.stop_propagation();
            if !open {
                send(&toggling, Action::OpenInbox, cx);
            }
        })
        .child(
            IconButton::new("title-inbox", Icon::Inbox)
                .size(ButtonSize::Xs)
                .plain()
                .selected(open)
                .when(!open, |button| button.tooltip(tr("window_bar.inbox"))),
        )
        .children(popout(session, room, cx))
}
