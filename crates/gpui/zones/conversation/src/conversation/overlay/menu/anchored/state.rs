use gpui::{Context, Entity, FocusHandle, Pixels, Point, Window};
use selixyyap_chat::{ChatEvent, ProfileMenu};
use selixyyap_gpui_session::Session;

pub(crate) enum Anchor {
    Person(String),
    Bell(String),
    Profile(String, ProfileMenu),
}

pub(super) struct Open {
    pub target: Anchor,
    pub position: Point<Pixels>,
    back: Option<FocusHandle>,
}

pub(crate) struct AnchoredMenu {
    pub(super) session: Entity<Session>,
    pub(super) focus: FocusHandle,
    pub(super) open: Option<Open>,
}

impl AnchoredMenu {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.subscribe_in(&session, window, Self::heard).detach();
        Self {
            session,
            focus: cx.focus_handle(),
            open: None,
        }
    }

    fn heard(
        &mut self,
        _: &Entity<Session>,
        event: &ChatEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let (target, position) = match event {
            ChatEvent::PersonMenu { user, position } => (Anchor::Person(user.clone()), *position),
            ChatEvent::BellMenu { room, position } => (Anchor::Bell(room.clone()), *position),
            ChatEvent::ProfileMenu {
                user,
                menu,
                corner,
            } => (Anchor::Profile(user.clone(), *menu), *corner),
            _ => return,
        };
        let back = match self.open.take() {
            Some(open) => open.back,
            None => window.focused(cx),
        };
        self.open = Some(Open {
            target,
            position,
            back,
        });
        window.focus(&self.focus);
        cx.notify();
    }

    pub(super) fn close(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(open) = self.open.take() else {
            return;
        };
        if let Some(back) = open.back.filter(|_| self.focus.is_focused(window)) {
            window.focus(&back);
        }
        cx.notify();
    }
}
