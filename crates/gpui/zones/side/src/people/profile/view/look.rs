use std::sync::Arc;

use gpui::{App, Entity, Hsla};
use selixyyap_chat::{ChatContext, Surface};
use selixyyap_core::{
    application::{AppState, Cosmetics, ProfileView},
    chat::ProfileEffect,
};
use selixyyap_gpui_session::Session;
use selixyyap_layout::Animate;
use selixyyap_profile::worn_effect_shared;

pub struct SheetLook {
    pub cosmetics: Cosmetics,
    pub chat: ChatContext,
    pub ground: Hsla,
    pub dated: bool,
    pub effect: Option<Arc<ProfileEffect>>,
    pub silent: bool,
    pub nickname: Option<String>,
}

impl SheetLook {
    pub fn in_session(
        session: &Entity<Session>,
        view: &ProfileView,
        ground: Hsla,
        cx: &App,
    ) -> Self {
        let session_ref = session.read(cx);
        Self::of(
            session_ref.state(),
            view,
            Session::chat(session, Surface::default(), cx),
            ground,
            view.large,
            session_ref.layout().prefs.animate == Animate::Never,
        )
    }

    pub fn of(
        state: &AppState,
        view: &ProfileView,
        chat: ChatContext,
        ground: Hsla,
        dated: bool,
        silent: bool,
    ) -> Self {
        let profile = &view.profile;
        Self {
            cosmetics: state.cosmetics,
            chat,
            ground,
            dated,
            effect: worn_effect_shared(state, profile).cloned(),
            silent,
            nickname: state
                .friends
                .iter()
                .filter(|_| !view.server)
                .find(|friend| friend.id == profile.id)
                .and_then(|friend| friend.nickname.clone()),
        }
    }
}
