use gpui::{Context, Corner, Entity, EventEmitter, FocusHandle, Pixels, Point, Window};
use selixyyap_chat::ChatEvent;
use selixyyap_gpui_session::Session;

use super::Choices;

pub(in crate::conversation::overlay::menu) struct Open {
    pub item: String,
    pub position: Point<Pixels>,
    pub anchor: Corner,
    back: Option<FocusHandle>,
}

#[derive(Clone, Debug)]
pub(crate) struct AddReaction {
    pub item: String,
    pub position: Point<Pixels>,
}

impl EventEmitter<AddReaction> for MessageMenu {}

pub(crate) struct MessageMenu {
    pub(in crate::conversation::overlay::menu) session: Entity<Session>,
    pub(in crate::conversation::overlay::menu) focus: FocusHandle,
    pub(in crate::conversation::overlay::menu) open: Option<Open>,
}

impl MessageMenu {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.subscribe_in(&session, window, Self::heard).detach();
        cx.observe_in(&session, window, Self::follow).detach();
        Self {
            session,
            focus: cx.focus_handle(),
            open: None,
        }
    }

    fn heard(
        &mut self,
        session: &Entity<Session>,
        event: &ChatEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let ChatEvent::Menu {
            item,
            position,
            anchor,
        } = event
        else {
            return;
        };
        if Choices::of(session.read(cx).app(), item).is_none() {
            return;
        }
        let back = match self.open.take() {
            Some(open) => open.back,
            None => window.focused(cx),
        };
        self.open = Some(Open {
            item: item.clone(),
            position: *position,
            anchor: *anchor,
            back,
        });
        window.focus(&self.focus);
        cx.notify();
    }

    fn follow(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = &self.open else {
            return;
        };
        if Choices::of(session.read(cx).app(), &open.item).is_none() {
            self.close(window, cx);
        } else {
            cx.notify();
        }
    }

    pub(in crate::conversation::overlay::menu) fn close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(open) = self.open.take() else {
            return;
        };
        if let Some(back) = open.back.filter(|_| self.focus.is_focused(window)) {
            window.focus(&back);
        }
        cx.notify();
    }
}
