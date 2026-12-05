use gpui::{Context, Div, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, auth_box};

use crate::{
    common::{body, title},
    screen::SignIn,
};

pub(super) fn captcha(cx: &mut Context<'_, SignIn>) -> Div {
    let again = Button::new("signin-captcha", tr("signin.open_it_again"))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Lg)
        .w_full()
        .on_click(cx.listener(|signin, _, _, cx| signin.send(Action::OpenDiscordCaptcha, cx)));
    column()
        .child(title(tr("signin.solve_the_captcha_in_your_browser")))
        .child(body(tr("signin.discord_wants_to_check_you_re_a_person_b")).text_center())
        .child(again)
}

pub(super) fn disabled(deleting: bool, cx: &mut Context<'_, SignIn>) -> Div {
    let heading = match deleting {
        true => tr("signin.account_scheduled_for_deletion"),
        false => tr("signin.account_disabled"),
    };
    let restore = Button::new("signin-restore", tr("signin.restore_account"))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Lg)
        .w_full()
        .on_click(cx.listener(|signin, _, _, cx| signin.log_in(true, cx)));
    let back = Button::new("signin-disabled-back", tr("signin.go_back"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .w_full()
        .on_click(cx.listener(|signin, _, _, cx| signin.back(cx)));
    column().child(title(heading)).child(restore).child(back)
}

fn column() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .justify_center()
        .gap(px(auth_box::FIELD_GAP))
}
