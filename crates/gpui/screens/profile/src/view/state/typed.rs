use gpui::{Context, Entity};
use selixyyap_core::application::{Action, ProfileText};
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use crate::view::ProfileEditor;

impl ProfileEditor {
    pub(super) fn typed(
        &mut self,
        field: ProfileText,
        input: &Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<'_, Self>,
    ) {
        if *event == TextInputEvent::Changed {
            let text = input.read(cx).text().to_owned();
            self.send(Action::WriteProfile { field, text }, cx);
        }
    }
}
