use gpui::{Context, IntoElement, ParentElement, Render, Window, prelude::FluentBuilder};
use selixyyap_core::application::SignInStep;
use selixyyap_gpui_kit::AuthPage;

use super::SignIn;
use crate::{form::form, link::link_panel};

impl Render for SignIn {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let page = &self.session.read(cx).state().discord_sign_in;
        let qr = page.step == SignInStep::Password && page.captcha.is_none();
        AuthPage::new()
            .child(form(self, cx))
            .when(qr, |auth| auth.child(link_panel(self, cx)))
    }
}
