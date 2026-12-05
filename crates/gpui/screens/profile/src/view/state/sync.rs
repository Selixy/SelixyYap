use std::sync::Arc;

use gpui::{Context, Entity};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{ProfileEditor as CoreProfileEditor, ProfileText},
    chat::ProfilePicture,
};
use selixyyap_gpui_session::Session;
use selixyyap_profile::{picked_url, preview};

use crate::view::ProfileEditor;

pub type Made = Option<(u64, u64)>;

impl ProfileEditor {
    pub(in crate::view) fn sync(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let state = session.read(cx).state();
        let made = state
            .profile_editor
            .is_some()
            .then_some((state.profile_editor_changes, state.list_changes));
        if made == self.made {
            return;
        }
        self.made = made;
        let Some(core) = state.profile_editor.clone() else {
            self.preview = None;
            self.style = None;
            cx.notify();
            return;
        };
        let view = preview(state, &core);
        if self.preview.as_deref() != Some(&view) {
            self.preview = Some(Arc::new(view));
        }
        let pictures = Session::chat(&session, Surface::default(), cx).pictures;
        for kind in [ProfilePicture::Avatar, ProfilePicture::Banner] {
            if let (_, Some(picked)) = core.picture(kind) {
                pictures.insert(&picked_url(kind, core.picture_edits), picked);
            }
        }
        self.fill(&core, cx);
        cx.notify();
    }

    fn fill(&mut self, core: &CoreProfileEditor, cx: &mut Context<'_, Self>) {
        for (field, input) in &self.fields.texts {
            let value = match field {
                ProfileText::Name => &core.name,
                ProfileText::Pronouns => &core.pronouns,
                ProfileText::Bio => &core.bio,
                ProfileText::Colour => &core.colour,
                ProfileText::ThemeTop => &core.theme_top,
                ProfileText::ThemeBottom => &core.theme_bottom,
            };
            if input.read(cx).text() != value {
                input.update(cx, |input, cx| input.set_text(value, cx));
            }
        }
    }
}
