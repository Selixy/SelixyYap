mod field;
mod mfa;
mod notices;
mod password;

use gpui::{Context, Div};
use selixyyap_core::application::SignInStep;

use crate::screen::SignIn;

pub(crate) fn form(signin: &SignIn, cx: &mut Context<'_, SignIn>) -> Div {
    let page = &signin.session.read(cx).state().discord_sign_in;
    if page.captcha.is_some() {
        return notices::captcha(cx);
    }
    match page.step {
        SignInStep::Password => password::password_form(signin, cx),
        SignInStep::Mfa { .. } => mfa::mfa_form(signin, cx),
        SignInStep::Disabled { deleting } => notices::disabled(deleting, cx),
    }
}
