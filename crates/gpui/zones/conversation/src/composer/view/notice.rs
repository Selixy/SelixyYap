use gpui::{App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Spinner, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::frame::{BOX_PADDING, boxed};
use crate::conversation::common::sends;

const TYPING_HEIGHT: f32 = 8.0;

pub(super) fn closed(words: String, cx: &App) -> impl IntoElement {
    boxed(cx)
        .px(px(metrics::SPACE_MD))
        .py(px(BOX_PADDING))
        .text_color(color(theme(cx).muted))
        .child(words)
}

fn answer(session: &Entity<Session>, accept: bool) -> Button {
    let (id, label, kind) = if accept {
        ("request-accept", tr("common.accept"), ButtonKind::Primary)
    } else {
        ("request-ignore", tr("common.ignore"), ButtonKind::Secondary)
    };
    Button::new(id, label)
        .kind(kind)
        .size(ButtonSize::Sm)
        .on_click(sends(session, move || Action::AnswerRequest(accept)))
}

pub(super) fn request(session: &Entity<Session>, title: String, cx: &App) -> impl IntoElement {
    let theme = theme(cx);
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .text_color(color(theme.text))
                .child(title),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme.secondary))
                .child(tr("composer.accept_to_reply_ignoring_removes_it_with")),
        );
    boxed(cx)
        .flex_row()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .p(px(metrics::SPACE_SM))
        .child(words)
        .child(answer(session, false))
        .child(answer(session, true))
}

pub(super) fn typing(words: String, cx: &App) -> impl IntoElement {
    let line = div()
        .flex()
        .items_center()
        .w_full()
        .h(px(TYPING_HEIGHT))
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme(cx).secondary));
    if words.is_empty() {
        return line;
    }
    line.child(Spinner::typing("typing").color(color(theme(cx).text)))
        .child(div().min_w_0().truncate().child(words))
}
