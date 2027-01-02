use gpui::{
    Context, Div, FontWeight, HighlightStyle, ParentElement, SharedString, Styled, StyledText, div,
    px,
};
use selixyyap_core::{
    application::{Action, DiscordLink},
    i18n::{self, tr},
    links,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, auth_box};

use super::square::square;
use crate::{
    common::{body, link, opens, title},
    screen::SignIn,
};

pub(crate) fn link_panel(signin: &SignIn, cx: &mut Context<'_, SignIn>) -> Div {
    let state = signin.session.read(cx).state().discord_link.clone();
    let code = signin.qr.as_ref().map(|(_, code)| code.clone());
    let column = div()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(auth_box::SIDE_COLUMN));
    match state {
        Some(DiscordLink::Scanned(name)) => column.child(scanned(&name, cx)),
        Some(DiscordLink::Failed(note)) => column
            .child(square(None))
            .child(title(tr("signin.log_in_with_qr_code")).mt(px(auth_box::QR_TEXT_GAP)))
            .child(
                body(SharedString::from(note))
                    .text_center()
                    .mt(px(auth_box::SUBTITLE_GAP)),
            )
            .child(
                Button::new("signin-refresh", tr("signin.refresh"))
                    .kind(ButtonKind::Primary)
                    .size(ButtonSize::Lg)
                    .mt(px(auth_box::SUBTITLE_GAP))
                    .on_click(cx.listener(|signin, _, _, cx| {
                        signin.send(Action::LinkDiscord, cx);
                    })),
            ),
        _ => column
            .child(square(code))
            .child(title(tr("signin.log_in_with_qr_code")).mt(px(auth_box::QR_TEXT_GAP)))
            .child(scan_this().mt(px(auth_box::SUBTITLE_GAP)))
            .child(
                link(
                    "signin-passkey",
                    tr("signin.or_sign_in_with_a_passkey"),
                    opens(links::LOGIN),
                )
                .mt(px(auth_box::SUBTITLE_GAP)),
            ),
    }
}

fn scan_this() -> Div {
    let (before, bold, after) = (
        tr("signin.scan_this_with_the"),
        tr("signin.discord_mobile_app"),
        tr("signin.to_log_in_instantly"),
    );
    let strong = before.len()..before.len() + bold.len();
    let weight = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        ..HighlightStyle::default()
    };
    let words = StyledText::new(format!("{before}{bold}{after}"));
    body(words.with_highlights([(strong, weight)])).text_center()
}

fn scanned(name: &str, cx: &mut Context<'_, SignIn>) -> Div {
    let this = cx.entity();
    let restart = move |_: &mut gpui::Window, cx: &mut gpui::App| {
        this.update(cx, |signin, cx| signin.send(Action::CancelDiscordLink, cx));
    };
    let as_who = i18n::fill(tr("signin.logging_in_as"), &[&name]);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(auth_box::SUBTITLE_GAP))
        .child(title(tr("signin.check_your_phone")))
        .child(body(SharedString::from(as_who)).text_center())
        .child(link(
            "signin-not-me",
            tr("signin.not_me_start_over"),
            restart,
        ))
}
