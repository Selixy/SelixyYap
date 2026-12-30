use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{auth_box, metrics};

use super::{list::accounts, menu::account_menu};
use crate::{
    common::{body, text, title},
    screen::SignIn,
};

pub(crate) fn choose_account(signin: &SignIn, cx: &Context<'_, SignIn>) -> Div {
    let add = text(
        tr("account.add_an_account"),
        metrics::SMALL_TEXT_SIZE,
        metrics::SMALL_LINE_HEIGHT,
        auth_box::TITLE,
    )
    .font_weight(FontWeight::MEDIUM)
    .id("choose-account-add")
    .cursor_pointer()
    .hover(|style| style.underline())
    .on_click(cx.listener(|signin, _, _, cx| signin.set_choice(false, cx)));
    let help = body(tr("signin.select_an_account_to_log_in_with"))
        .text_center()
        .mt(px(auth_box::SUBTITLE_GAP))
        .mb(px(auth_box::CHOOSE_ACCOUNT_HELP_GAP));
    let actions = div()
        .flex()
        .justify_center()
        .mt(px(auth_box::CHOOSE_ACCOUNT_ACTIONS_TOP))
        .mb(px(auth_box::CHOOSE_ACCOUNT_ACTIONS_BOTTOM))
        .child(add);
    div()
        .flex()
        .flex_col()
        .w_full()
        .child(title(tr("signin.choose_an_account")))
        .child(help)
        .child(accounts(signin, cx))
        .child(actions)
        .children(signin.menu.as_ref().map(|opened| account_menu(opened, cx)))
}
