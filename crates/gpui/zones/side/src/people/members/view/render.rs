use std::sync::Arc;

use gpui::{AnyElement, Context, IntoElement, Render, Window, div};
use selixyyap_chat::Surface;
use selixyyap_core::application::{Action, AppState, ProfileView};
use selixyyap_gpui_session::Session;
use selixyyap_layout::Animate;

use super::Members;
use crate::people::profile::{banner_buttons, full_profile};

enum Shown {
    Nothing,
    List,
    Profile(Arc<ProfileView>),
}

fn shown(state: &AppState, hidden: bool) -> Shown {
    if state.dm_screen.is_some() || state.browse.is_some() || state.search_shown().is_some() {
        return Shown::Nothing;
    }
    if state.aside.is_some() {
        return Shown::Nothing;
    }
    if state.lists_members() {
        return if hidden { Shown::Nothing } else { Shown::List };
    }
    state
        .panel_profile
        .as_ref()
        .filter(|_| state.profile_panel && state.one_to_one().is_some())
        .map_or(Shown::Nothing, |view| Shown::Profile(view.clone()))
}

impl Members {
    fn profile_panel(&mut self, view: &Arc<ProfileView>, cx: &Context<'_, Self>) -> AnyElement {
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let silent = self.session.read(cx).layout().prefs.animate == Animate::Never;
        let session = self.session.clone();
        let open = full_profile("profile-open", move |_, _, cx| {
            session.update(cx, |session, cx| {
                if let Some(room) = session.state().selected.clone() {
                    session.dispatch(Action::ShowDmProfile(room), cx);
                }
            });
        });
        let buttons = banner_buttons(&self.session, &chat, view, self.session.read(cx).state());
        self.profile
            .panel(
                view,
                self.session.read(cx).state(),
                (silent, open, buttons),
                chat,
                cx,
            )
            .into_any_element()
    }
}

impl Render for Members {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let content = match shown(self.session.read(cx).state(), self.hidden) {
            Shown::Nothing => return div().into_any_element(),
            Shown::List => self.list(cx),
            Shown::Profile(view) => self.profile_panel(&view, cx),
        };
        Session::sync_later(&self.session, window);
        content
    }
}
