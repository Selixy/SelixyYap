use gpui::{App, Context, Entity, ParentElement, Styled, Window, div, px};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, Application, MAX_ACCOUNTS},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{ButtonKind, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{
    menu::{Opened, account_menu},
    rows::row,
};
use crate::common::{Answer, Dialog, Host, Sheet, confirming, note};

pub(crate) struct Accounts {
    pub(super) menu: Option<Opened>,
}

impl Dialog for Accounts {
    type Key = ();

    fn key(app: &Application) -> Option<()> {
        app.state.manage_accounts.then_some(())
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self { menu: None }
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let room = app.state.discord_accounts.len() < MAX_ACCOUNTS;
        if answer == Answer::Dismiss && self.menu.take().is_some() {
            return None;
        }
        match answer {
            Answer::Dismiss => Some(Action::ManageDiscordAccounts(false)),
            Answer::Submit if room => Some(Action::AddDiscordAccount(true)),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let chat = Session::chat(session, Surface::Preview, cx);
        let state = &session.read(cx).app().state;
        let full = state.discord_accounts.len() >= MAX_ACCOUNTS;
        let rows = state
            .discord_accounts
            .iter()
            .enumerate()
            .map(|(at, account)| {
                let active = state.discord_active.as_ref() == Some(&account.id);
                row(at, account, active, &chat, cx)
            });
        let list = div()
            .flex()
            .flex_col()
            .rounded(px(metrics::RADIUS_SM))
            .bg(color(theme(cx).button_default))
            .children(rows);
        let limit = full.then(|| {
            let words = tr("account.you_can_switch_between_up_to_accounts");
            note(i18n::fill(words, &[&MAX_ACCOUNTS.to_string()]), cx)
        });
        let menu = self.menu.as_ref().map(|opened| account_menu(opened, cx));
        Sheet::new("accounts")
            .action_bar()
            .title(tr("account.manage_accounts"))
            .subtitle(tr("account.switch_accounts_log_in_log_out_go_wild"))
            .child(list)
            .children(limit)
            .overlay(menu)
            .footer(confirming(
                tr("account.add_an_account"),
                ButtonKind::Secondary,
                !full,
                cx,
            ))
    }
}
