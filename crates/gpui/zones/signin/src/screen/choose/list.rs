use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, Surface, people::Avatar};
use selixyyap_core::{
    application::Action,
    chat::{AccountLogin, SavedAccount},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, Spinner, auth_box, metrics, rgb_color};
use selixyyap_gpui_session::Session;

use super::menu::more;
use crate::{common::text, screen::SignIn};

pub(super) fn accounts(signin: &SignIn, cx: &Context<'_, SignIn>) -> Div {
    let chat = Session::chat(&signin.session, Surface::Preview, cx);
    let state = signin.session.read(cx).state();
    let checking = state.discord_accounts.iter().any(|account| {
        let login = state.discord_logins.get(&account.id);
        login.is_none_or(|login| *login == AccountLogin::Checking)
    });
    let list = div()
        .flex()
        .flex_col()
        .items_center()
        .rounded(px(metrics::RADIUS_SM))
        .bg(rgb_color(auth_box::ACCOUNT_LIST).opacity(auth_box::ACCOUNT_LIST_ALPHA));
    if checking {
        let spinner = Spinner::new("choose-account-checking");
        return list.child(div().m(px(metrics::SPACE_XS)).child(spinner));
    }
    let accounts = state.discord_accounts.clone();
    let logins = state.discord_logins.clone();
    let last = accounts.len().saturating_sub(1);
    list.children(accounts.iter().enumerate().flat_map(|(at, account)| {
        let invalid = logins.get(&account.id) == Some(&AccountLogin::Invalid);
        let separator = (at != last).then(separator);
        std::iter::once(card(at, account, invalid, &chat, cx)).chain(separator)
    }))
}

fn separator() -> AnyElement {
    let line = rgb_color(auth_box::ACCOUNT_SEPARATOR).opacity(auth_box::ACCOUNT_SEPARATOR_ALPHA);
    div()
        .w_full()
        .pl(px(metrics::SPACE_MD))
        .child(div().w_full().border_b_1().border_color(line))
        .into_any_element()
}

fn card(
    at: usize,
    account: &SavedAccount,
    invalid: bool,
    chat: &ChatContext,
    cx: &Context<'_, SignIn>,
) -> AnyElement {
    let name = match account.name.is_empty() {
        true => account.id.clone(),
        false => account.name.clone(),
    };
    let face = Avatar::new(("choose-account-face", at), name.clone(), chat.clone())
        .size(metrics::AVATAR)
        .picture(account.avatar.as_deref());
    let hint = invalid.then(|| {
        text(
            tr("signin.please_log_in_again"),
            metrics::SMALL_TEXT_SIZE,
            metrics::SMALL_LINE_HEIGHT,
            auth_box::CRITICAL,
        )
        .font_weight(FontWeight::SEMIBOLD)
    });
    let names = div()
        .flex()
        .flex_col()
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .ml(px(metrics::SPACE_XS))
        .child(
            text(
                name,
                metrics::TEXT_SIZE,
                metrics::NAV_LINE_HEIGHT,
                auth_box::TITLE,
            )
            .font_weight(FontWeight::SEMIBOLD)
            .truncate(),
        )
        .children(hint);
    div()
        .flex()
        .w_full()
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_SM))
        .child(
            div()
                .flex()
                .items_center()
                .w_full()
                .child(face)
                .child(names)
                .child(actions(at, account, invalid, cx)),
        )
        .into_any_element()
}

fn actions(at: usize, account: &SavedAccount, invalid: bool, cx: &Context<'_, SignIn>) -> Div {
    let id = account.id.clone();
    let log_in = Button::new(("choose-account-log-in", at), tr("account.log_in"))
        .kind(ButtonKind::Secondary)
        .on_click(cx.listener(move |signin, _, _, cx| match invalid {
            true => signin.set_choice(false, cx),
            false => signin.send(Action::SwitchDiscordAccount(id.clone()), cx),
        }));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .ml_auto()
        .child(log_in)
        .child(more(at, &account.id, cx))
}
