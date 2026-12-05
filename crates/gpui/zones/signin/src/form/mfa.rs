use gpui::{
    App, Context, Div, ParentElement, SharedString, Styled, Window, div, prelude::FluentBuilder,
    px,
};
use selixyyap_core::{
    application::{Action, SignInStep},
    discord_link::MfaMethod,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, auth_box};

use super::field::Field;
use crate::{
    common::{body, link, title},
    screen::SignIn,
};

const METHODS: [(MfaMethod, &str, &str); 3] = [
    (MfaMethod::Totp, "signin-totp", "signin.enter_2fa_verification_code"),
    (MfaMethod::Sms, "signin-sms", "signin.use_a_code_sent_to_your_phone"),
    (MfaMethod::Backup, "signin-backup", "signin.use_a_backup_code"),
];

pub(super) fn mfa_form(signin: &SignIn, cx: &mut Context<'_, SignIn>) -> Div {
    let page = &signin.session.read(cx).state().discord_sign_in;
    let SignInStep::Mfa { mfa, method } = &page.step else {
        return div();
    };
    let (method, sending) = (*method, page.sending);
    let has = [mfa.totp, mfa.sms, mfa.backup];
    let sent = page.sms_sent.clone();
    let label = METHODS
        .iter()
        .find(|(each, ..)| *each == method)
        .map_or("", |(.., key)| key);
    let code = Field {
        label: tr(label).into(),
        error: page.error("code"),
        input: &signin.code,
        height: auth_box::FIELD_HEIGHT,
        accessory: None,
    };
    let submit = Button::new("signin-confirm", tr("signin.log_in"))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Lg)
        .disabled(sending)
        .w_full()
        .on_click(cx.listener(|signin, _, _, cx| signin.submit(cx)));
    let others = METHODS
        .iter()
        .zip(has)
        .filter(|((each, ..), has)| *has && *each != method)
        .map(|((each, id, key), _)| link(*id, tr(key), choose(*each, cx)))
        .collect::<Vec<_>>();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .justify_center()
        .gap(px(auth_box::FIELD_GAP))
        .child(title(tr("signin.multi_factor_authentication")))
        .when_some(sent.filter(|_| method == MfaMethod::Sms), |form, phone| {
            let sent = i18n::fill(tr("signin.an_sms_was_sent_to"), &[&phone]);
            form.child(body(SharedString::from(sent)).text_center())
        })
        .child(code.render())
        .child(submit)
        .children(others)
        .child(link("signin-mfa-back", tr("signin.go_back"), back(cx)))
}

fn choose(
    method: MfaMethod,
    cx: &Context<'_, SignIn>,
) -> impl Fn(&mut Window, &mut App) + use<> {
    let this = cx.entity();
    move |_, cx| {
        this.update(cx, |signin, cx| signin.send(Action::ChooseMfaMethod(method), cx));
    }
}

fn back(cx: &Context<'_, SignIn>) -> impl Fn(&mut Window, &mut App) + use<> {
    let this = cx.entity();
    move |_, cx| this.update(cx, |signin, cx| signin.back(cx))
}
