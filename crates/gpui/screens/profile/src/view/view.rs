use std::sync::Arc;

use gpui::{Context, Entity, IntoElement, Render, Window, div};
use selixyyap_core::application::ProfileView;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_side::ProfilePanel;
use selixyyap_profile::NameDraft;

use super::{
    page::Pane,
    state::{Fields, Made},
};

pub struct ProfileEditor {
    pub(super) session: Entity<Session>,
    pub(super) fields: Fields,
    pub(super) preview: Option<Arc<ProfileView>>,
    pub(super) sheet: ProfilePanel,
    pub(super) style: Option<NameDraft>,
    pub(super) made: Made,
    pub(super) pane: Pane,
}

impl ProfileEditor {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, Self::sync).detach();
        let mut editor = Self {
            fields: Fields::new(cx),
            session: session.clone(),
            preview: None,
            sheet: ProfilePanel::default(),
            style: None,
            made: None,
            pane: Pane::default(),
        };
        editor.sync(session, cx);
        editor
    }
}

impl Render for ProfileEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let session = self.session.clone();
        let Some(core) = session.read(cx).state().profile_editor.as_ref() else {
            return div().into_any_element();
        };
        Session::sync_later(&session, window);
        self.page(core, cx)
            .unwrap_or_else(|| div().into_any_element())
    }
}
