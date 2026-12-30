use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use selixyyap_core::{application::Action, i18n::tr, links};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Icon, IconButton, auth_box, metrics,
};

use super::field::Field;
use crate::{
    common::{body, link, opens, text, title},
    screen::SignIn,
};

pub(super) fn password_form(signin: &SignIn, cx: &mut Context<'_, SignIn>) -> Div {
    let state = signin.session.read(cx).state();
    let back = (!state.adding_account && !state.discord_accounts.is_empty()).then(|| go_back(cx));
    let state = signin.session.read(cx).state();
    let page = &state.discord_sign_in;
    let (sending, adding) = (page.sending, state.adding_account);
    let eye = match signin.revealed {
        true => Icon::EyeOff,
        false => Icon::Eye,
    };
    let eye = IconButton::new("signin-reveal", eye)
        .plain()
        .size(ButtonSize::Sm)
        .on_click(cx.listener(|signin, _, _, cx| signin.reveal(cx)));
    let login = Field {
        label: tr("signin.email_or_phone").into(),
        error: page.error("login"),
        input: &signin.login,
        height: auth_box::LOGIN_FIELD_HEIGHT,
        accessory: None,
    };
    let password = Field {
        label: tr("signin.password").into(),
        error: page.error("password"),
        input: &signin.password,
        height: auth_box::FIELD_HEIGHT,
        accessory: Some(eye.into_any_element()),
    };
    let submit = Button::new("signin-log-in", tr("signin.log_in"))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Lg)
        .disabled(sending)
        .w_full()
        .on_click(cx.listener(|signin, _, _, cx| signin.log_in(false, cx)));
    let note = page.note.clone().map(|note| {
        text(
            note,
            metrics::SMALL_TEXT_SIZE,
            metrics::SMALL_LINE_HEIGHT,
            auth_box::CRITICAL,
        )
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .justify_center()
        .children(back)
        .child(title(tr("signin.welcome_back")))
        .child(
            body(tr("signin.so_excited_to_see_you_again"))
                .text_center()
                .mt(px(auth_box::SUBTITLE_GAP)),
        )
        .child(login.render().mt(px(auth_box::FIELD_GAP)))
        .child(password.render().mt(px(auth_box::FIELD_GAP)))
        .child(
            div()
                .flex()
                .mt(px(auth_box::LINK_GAP))
                .child(link(
                    "signin-forgot",
                    tr("signin.forgot_your_password"),
                    opens(links::LOGIN),
                )),
        )
        .child(div().mt(px(auth_box::FIELD_GAP)).child(submit))
        .when_some(note, |form, note| form.child(note.mt(px(auth_box::LINK_GAP))))
        .child(need_account(adding, cx).mt(px(auth_box::NEED_ACCOUNT_GAP)))
}

fn need_account(adding: bool, cx: &mut Context<'_, SignIn>) -> Div {
    let this = cx.entity();
    let back = move |_: &mut gpui::Window, cx: &mut gpui::App| {
        this.update(cx, |signin, cx| signin.send(Action::AddDiscordAccount(false), cx));
    };
    div()
        .flex()
        .gap(px(metrics::SPACE_XXS))
        .child(text(
            tr("signin.need_an_account"),
            metrics::SMALL_TEXT_SIZE,
            metrics::TINY_LINE_HEIGHT,
            auth_box::MUTED,
        ))
        .child(link(
            "signin-register",
            tr("signin.register"),
            opens(links::REGISTER),
        ))
        .when(adding, |row| {
            row.child(div().flex_1())
                .child(link("signin-back", tr("signin.go_back"), back))
        })
}

fn go_back(cx: &Context<'_, SignIn>) -> Div {
    let back = Button::new("signin-choose-account", tr("signin.go_back"))
        .kind(ButtonKind::Secondary)
        .icon(Icon::ChevronSmallLeft)
        .on_click(cx.listener(|signin, _, _, cx| {
            signin.send(Action::CancelDiscordLink, cx);
            signin.set_choice(true, cx);
        }));
    div().flex().mb(px(auth_box::GO_BACK_GAP)).child(back)
}
