use std::ops::Range;

use gpui::{
    App, Div, Entity, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled, div, px,
};
use selixyyap_core::{
    application::Action,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, FitText, Spinner, color, metrics, theme,
};
use selixyyap_gpui_session::Session;

use super::frame::{BOX_PADDING, boxed};
use crate::conversation::common::sends;

const TYPING_FIT_RESERVE: f32 = 56.0;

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

fn marked(words: &str, names: &[String]) -> Vec<Range<usize>> {
    let mut from = 0;
    names
        .iter()
        .filter_map(|name| {
            let start = from + words[from..].find(name.as_str())?;
            from = start + name.len();
            Some(start..from)
        })
        .collect()
}

pub(super) fn typing(words: &str, names: &[String], cx: &App) -> Option<Div> {
    if words.is_empty() {
        return None;
    }
    let theme = theme(cx);
    let strong = HighlightStyle {
        color: Some(color(theme.text)),
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    let people = tr("typing.several_people").to_string();
    let several = fill(tr("typing.several"), &[&people]);
    let text = FitText::new(
        words.to_owned(),
        marked(words, names),
        several.clone(),
        marked(&several, &[people]),
    )
    .reserve(px(TYPING_FIT_RESERVE))
    .strong(strong);
    let line = div()
        .absolute()
        .top(px(-metrics::TYPING_HEIGHT))
        .left(px(-metrics::SPACE_XS))
        .right(px(-metrics::SPACE_XS))
        .flex()
        .items_center()
        .h(px(metrics::TYPING_HEIGHT))
        .pl(px(metrics::TYPING_INSET))
        .gap(px(metrics::TYPING_TEXT_GAP))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.secondary))
        .child(Spinner::typing("typing").color(color(theme.text)))
        .child(div().flex_1().min_w_0().child(text));
    Some(line)
}
