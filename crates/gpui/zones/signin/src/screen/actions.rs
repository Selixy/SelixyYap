use gpui::Context;
use selixyyap_core::application::{Action, SignInStep};

use super::SignIn;

impl SignIn {
    pub(crate) fn send(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }

    pub(crate) fn submit(&mut self, cx: &mut Context<'_, Self>) {
        let step = self.session.read(cx).state().discord_sign_in.step.clone();
        match step {
            SignInStep::Mfa { .. } => {
                let code = self.code.read(cx).text().to_owned();
                self.send(Action::ConfirmDiscordMfa(code), cx);
            }
            SignInStep::Password => self.log_in(false, cx),
            SignInStep::Disabled { .. } => self.log_in(true, cx),
        }
    }

    pub(crate) fn log_in(&mut self, undelete: bool, cx: &mut Context<'_, Self>) {
        let action = Action::SignInDiscord {
            login: self.login.read(cx).text().to_owned(),
            password: self.password.read(cx).text().to_owned(),
            undelete,
        };
        self.send(action, cx);
    }

    pub(crate) fn reveal(&mut self, cx: &mut Context<'_, Self>) {
        self.revealed = !self.revealed;
        let masked = !self.revealed;
        self.password
            .update(cx, |password, cx| password.set_masked(masked, cx));
        cx.notify();
    }

    pub(crate) fn back(&mut self, cx: &mut Context<'_, Self>) {
        self.code.update(cx, |code, cx| code.clear(cx));
        self.send(Action::SignInBack, cx);
    }
}
