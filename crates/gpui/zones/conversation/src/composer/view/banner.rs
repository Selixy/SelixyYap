use gpui::{App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::Action,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, IconButton, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{composer::Banner, conversation::common::sends};

fn cancel(session: &Entity<Session>) -> IconButton {
    IconButton::new("composer-cancel", Icon::X)
        .size(ButtonSize::Xs)
        .tooltip(tr("composer.cancel_reply"))
        .on_click(sends(session, || Action::CancelCompose))
}

fn toggle(session: &Entity<Session>, ping: bool) -> Button {
    let (label, kind) = if ping {
        (tr("composer.on"), ButtonKind::Primary)
    } else {
        (tr("composer.off"), ButtonKind::Secondary)
    };
    Button::new("composer-toggle", label)
        .kind(kind)
        .size(ButtonSize::Xs)
        .on_click(sends(session, || Action::ToggleReplyPing { aside: false }))
}

pub(super) fn banner(
    session: &Entity<Session>,
    banner: &Banner,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let Banner::Reply { author, line, ping } = banner;
    let words = i18n::fill(tr("composer.replying_to_0_1"), &[author, line]);
    div()
        .flex()
        .items_center()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .bg(color(theme.raised))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.secondary))
        .child(div().flex_1().min_w_0().truncate().child(words))
        .child(toggle(session, *ping))
        .child(cancel(session))
}
