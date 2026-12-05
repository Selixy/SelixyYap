use gpui::{Context, Entity};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use crate::composer::{Banner, Composer};

pub(in crate::composer) fn written(editing: bool, text: String) -> Action {
    if editing {
        Action::SetEditText(text)
    } else {
        Action::SetDraft(text)
    }
}

impl Composer {
    pub(in crate::composer::state) fn typed(
        &mut self,
        input: Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<'_, Self>,
    ) {
        let editing = self.facts.banner == Some(Banner::Edit);
        let action = match event {
            TextInputEvent::Changed => written(editing, input.read(cx).text().to_owned()),
            TextInputEvent::Submitted if editing => Action::SaveEdit,
            TextInputEvent::Submitted => Action::Send,
            TextInputEvent::Cancelled if editing => Action::CancelEdit,
            TextInputEvent::Cancelled if self.facts.banner.is_some() => Action::CancelCompose,
            TextInputEvent::Cancelled => return,
        };
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }
}
