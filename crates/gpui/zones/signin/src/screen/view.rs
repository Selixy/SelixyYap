use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, prelude::FluentBuilder, px,
};
use selixyyap_core::application::SignInStep;
use selixyyap_gpui_kit::{AuthPage, auth_box};

use super::{SignIn, choose::choose_account};
use crate::{form::form, link::link_panel};

impl Render for SignIn {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.choosing(self.session.read(cx).state()) {
            return AuthPage::new()
                .w(px(auth_box::BOX_WIDTH))
                .pt(px(auth_box::CHOOSE_ACCOUNT_TOP))
                .px(px(auth_box::CHOOSE_ACCOUNT_SIDE))
                .pb(px(auth_box::CHOOSE_ACCOUNT_BOTTOM))
                .child(choose_account(self, cx));
        }
        let page = &self.session.read(cx).state().discord_sign_in;
        let qr = page.step == SignInStep::Password && page.captcha.is_none();
        AuthPage::new()
            .child(form(self, cx))
            .when(qr, |auth| auth.child(link_panel(self, cx)))
    }
}
