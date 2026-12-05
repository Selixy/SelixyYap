use gpui::{
    AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
};
use selixyyap_core::application::DmScreen;
use selixyyap_dialogs::dm_screen;
use selixyyap_gpui_session::Session;

use super::{browse::Browse, friends::Friends};

pub struct Pages {
    session: Entity<Session>,
    friends: Entity<Friends>,
    browse: Entity<Browse>,
    beneath: Option<AnyView>,
}

impl Pages {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self {
            friends: cx.new(|cx| Friends::new(session.clone(), window, cx)),
            browse: cx.new(|cx| Browse::new(session.clone(), window, cx)),
            session,
            beneath: None,
        }
    }

    pub fn set_beneath(&mut self, beneath: AnyView) {
        self.beneath = Some(beneath);
    }
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        let shown: Option<AnyView> = if state.browse.is_some() {
            Some(self.browse.clone().into())
        } else if dm_screen(state) == Some(DmScreen::Contacts) {
            Some(self.friends.clone().into())
        } else {
            self.beneath.clone()
        };
        div().flex().flex_1().size_full().min_w_0().children(shown)
    }
}
