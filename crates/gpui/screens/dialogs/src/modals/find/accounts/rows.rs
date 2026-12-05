use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{application::Action, chat::SavedAccount, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, color, metrics, positive_text_color, theme};

use super::{Accounts, menu::more};
use crate::common::{Host, clicked};

fn names(name: String, active: bool, cx: &Context<'_, Host<Accounts>>) -> Div {
    let hint = active.then(|| {
        div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(positive_text_color(cx))
            .child(tr("account.active_account"))
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme(cx).text))
                .truncate()
                .child(name),
        )
        .children(hint)
}

pub(super) fn row(
    at: usize,
    account: &SavedAccount,
    active: bool,
    chat: &ChatContext,
    cx: &Context<'_, Host<Accounts>>,
) -> Div {
    let name = match account.name.is_empty() {
        true => account.id.clone(),
        false => account.name.clone(),
    };
    let face = Avatar::new(("account-face", at), name.clone(), chat.clone())
        .size(metrics::AVATAR)
        .picture(account.avatar.as_deref());
    let switch = account.id.clone();
    let log_in = (!active).then(|| {
        Button::new(("account-log-in", at), tr("signin.log_in"))
            .kind(ButtonKind::Primary)
            .on_click(clicked(
                move |_: &mut Accounts| Some(Action::SwitchDiscordAccount(switch.clone())),
                cx,
            ))
    });
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_SM))
        .child(face)
        .child(names(name, active, cx))
        .children(log_in)
        .child(more(at, &account.id, cx))
}
