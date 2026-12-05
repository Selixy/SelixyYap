use gpui::{Context, Entity};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use super::ThreadPanel;

impl ThreadPanel {
    pub(in crate::threads::panel) fn editing(&self, cx: &Context<'_, Self>) -> bool {
        let edit = self.session.read(cx).state().edit();
        edit.is_some_and(|edit| Some(&edit.room) == self.room.as_ref())
    }

    pub(super) fn typed(
        &mut self,
        input: Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<'_, Self>,
    ) {
        let editing = self.editing(cx);
        let replying = self.session.read(cx).state().aside_compose().is_some();
        let text = input.read(cx).text().to_owned();
        let action = match event {
            TextInputEvent::Changed if editing => Action::SetEditText(text),
            TextInputEvent::Changed => Action::SetAsideDraft(text),
            TextInputEvent::Submitted if editing => Action::SaveEdit,
            TextInputEvent::Submitted => Action::SendAside,
            TextInputEvent::Cancelled if editing => Action::CancelEdit,
            TextInputEvent::Cancelled if replying => Action::CancelAsideCompose,
            TextInputEvent::Cancelled => return,
        };
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }
}
