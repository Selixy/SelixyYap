use gpui::{Context, Entity, FocusHandle, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

pub(crate) struct ConfirmDelete {
    pub(in crate::conversation::overlay::dialog::confirm) session: Entity<Session>,
    pub(in crate::conversation::overlay::dialog::confirm) focus: FocusHandle,
    pub(in crate::conversation::overlay::dialog::confirm) asked: Option<String>,
    back: Option<FocusHandle>,
}

impl ConfirmDelete {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe_in(&session, window, Self::follow).detach();
        let mut confirm = Self {
            session: session.clone(),
            focus: cx.focus_handle(),
            asked: None,
            back: None,
        };
        confirm.follow(session, window, cx);
        confirm
    }

    fn follow(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let asked = session.read(cx).state().confirm_delete.clone();
        if asked == self.asked {
            if asked.is_some() {
                cx.notify();
            }
            return;
        }
        if self.asked.is_none() {
            self.back = window.focused(cx);
            window.focus(&self.focus);
        } else if asked.is_none()
            && let Some(back) = self.back.take()
            && self.focus.is_focused(window)
        {
            window.focus(&back);
        }
        self.asked = asked;
        cx.notify();
    }

    pub(in crate::conversation::overlay::dialog::confirm) fn answer(
        &mut self,
        delete: bool,
        cx: &mut Context<'_, Self>,
    ) {
        let action = if delete {
            Action::ConfirmDelete
        } else {
            Action::CancelDelete
        };
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }
}
