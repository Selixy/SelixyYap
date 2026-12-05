use gpui::{Context, Window};
use selixyyap_core::application::{Action, EmojiInput};

use crate::{
    common::Want,
    root::{Local, ServerSettings},
};

pub(super) const RENAME: &str = "emoji-rename";

pub(crate) fn rename_fields(local: &Local) -> Vec<Want> {
    let Some((id, name)) = &local.renaming else {
        return Vec::new();
    };
    let mut want = Want::new(RENAME, name.clone(), |screen, item, text, _| {
        screen.local.renaming = Some((item.to_owned(), text));
    })
    .submit(|screen, _, cx| screen.commit_rename(cx))
    .focused();
    want.item = id.clone();
    vec![want]
}

impl ServerSettings {
    pub(crate) fn rename(
        &mut self,
        id: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self
            .local
            .renaming
            .as_ref()
            .is_some_and(|(held, _)| *held != id)
        {
            self.commit_rename(cx);
        }
        self.local.renaming = Some((id, name));
        self.follow(window, cx);
    }

    pub(crate) fn commit_rename(&mut self, cx: &mut Context<'_, Self>) {
        if let Some((id, name)) = self.local.renaming.take() {
            self.dispatch(Action::Emoji(EmojiInput::Rename { id, name }), cx);
            cx.notify();
        }
    }
}
