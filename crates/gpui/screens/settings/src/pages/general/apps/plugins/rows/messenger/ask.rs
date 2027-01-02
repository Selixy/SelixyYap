use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::Action,
    bridges::AskKind,
    i18n::{self, tr},
    network::Network,
};
use selixyyap_gpui_kit::{ButtonKind, QR_LIGHT, auth_box, metrics, rgb_color};

use super::account::press;
use crate::common::{Ui, button, note, problem};

fn stack() -> Div {
    div().flex().flex_col().gap(px(metrics::SPACE_SM))
}

fn line() -> Div {
    div().flex().items_center().gap(px(metrics::SPACE_XS))
}

pub(super) fn risk(ui: Ui<'_>, network: Network) -> AnyElement {
    let words = i18n::fill(
        tr("settings.messengers.doesn_t_allow_apps_like_selixyyap_on_per"),
        &[&network.label()],
    );
    let link = press(
        ui,
        "messenger-accept",
        tr("settings.messengers.i_understand_link"),
        ButtonKind::Primary,
        Some(move || Action::BridgeLink(network)),
    );
    let cancel = press(
        ui,
        "messenger-refuse",
        tr("common.cancel"),
        ButtonKind::Secondary,
        Some(move || Action::BridgeCancel(network)),
    );
    stack()
        .child(problem(ui, words))
        .child(line().child(link).child(cancel))
        .into_any_element()
}

pub(super) fn code(ui: Ui<'_>) -> AnyElement {
    let drawn = ui.screen.plugins.link.code.as_ref();
    let picture = drawn
        .and_then(|(_, _, code)| code.clone())
        .map(|code| code.picture(auth_box::QR_BOX - 2.0 * auth_box::QR_INSET));
    let square = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(auth_box::QR_BOX))
        .rounded(px(metrics::RADIUS_XS))
        .bg(rgb_color(QR_LIGHT))
        .children(picture);
    let about = tr("settings.messengers.open_the_messenger_on_your_phone_go_to_l");
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_LG))
        .child(square)
        .child(note(ui, about).flex_1().min_w_0())
        .into_any_element()
}

fn label(kind: &AskKind) -> &'static str {
    match kind {
        AskKind::Password => tr("common.name_2"),
        AskKind::Cookies => tr("settings.messengers.cookies"),
        AskKind::Pin => tr("settings.messengers.pin"),
        _ => tr("settings.messengers.code"),
    }
}

pub(super) fn question(
    ui: Ui<'_>,
    network: Network,
    kind: &AskKind,
    words: [&String; 2],
) -> AnyElement {
    let said = words.into_iter().filter(|words| !words.is_empty());
    let parts = stack().children(said.map(|words| note(ui, words.clone())));
    if *kind == AskKind::PairCode {
        return parts.into_any_element();
    }
    let form = &ui.screen.plugins.link;
    let password = ui.screen.with_password(kind);
    let named = if password && *kind == AskKind::Cookies {
        label(&AskKind::Password)
    } else {
        label(kind)
    };
    let other = (*kind == AskKind::Cookies).then(|| {
        let words = if password {
            tr("settings.messengers.use_cookies_instead")
        } else {
            tr("settings.messengers.use_a_name_and_password_instead")
        };
        let swap = ui.handle.act(move |screen, _, cx| {
            screen.plugins.link.credentials = !password;
            screen.plugins.link.clear(cx);
        });
        button("messenger-other", words, ButtonKind::Secondary, Some(swap))
    });
    let skip = (*kind == AskKind::Pin).then(|| {
        press(
            ui,
            "messenger-skip",
            tr("settings.messengers.continue_without_restoring"),
            ButtonKind::Secondary,
            Some(move || Action::BridgeAnswer {
                network,
                answer: String::new(),
            }),
        )
    });
    let asked = kind.clone();
    let send = ui.screen.link_ready(kind, ui.cx).then(|| {
        ui.handle
            .act(move |screen, _, cx| screen.answer_link(network, &asked, cx))
    });
    let send = button(
        "messenger-send",
        tr("common.send"),
        ButtonKind::Primary,
        send,
    );
    parts
        .child(note(ui, named))
        .child(form.answer.clone())
        .children(password.then(|| note(ui, tr("common.password"))))
        .children(password.then(|| form.secret.clone()))
        .child(line().child(send).children(skip).children(other))
        .into_any_element()
}
