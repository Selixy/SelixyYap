use gpui::{Context, PathPromptOptions, SharedString};
use selixyyap_core::{application::Action, chat::ProfilePicture};
use selixyyap_profile::picture_words;

use crate::view::ProfileEditor;

impl ProfileEditor {
    pub(in crate::view) fn send(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }

    pub(in crate::view) fn pick(&mut self, kind: ProfilePicture, cx: &mut Context<'_, Self>) {
        let (title, _) = picture_words(kind, true);
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(title)),
        });
        cx.spawn(async move |editor, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.into_iter().next()
            {
                editor
                    .update(cx, |editor, cx| {
                        editor.send(Action::PickProfilePicture { kind, path }, cx);
                    })
                    .ok();
            }
        })
        .detach();
    }
}
