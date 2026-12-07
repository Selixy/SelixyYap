use gpui::{
    AnyElement, FontWeight, HighlightStyle, Hsla, IntoElement, ParentElement, Styled, StyledText,
    div, px,
};
use selixyyap_core::{
    application::{AuditSpan, AuditWords},
    clock,
};

use crate::common::Ui;

pub(super) fn words(ui: Ui<'_>, words: &AuditWords, size: f32, ink: Hsla, now: u64) -> AnyElement {
    let twelve_hour = ui.handle.session().read(ui.cx).twelve_hour();
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::MEDIUM),
        color: Some(ui.ink(|theme| theme.text)),
        ..Default::default()
    };
    let mut text = String::new();
    let mut marks = Vec::new();
    for piece in words.spans() {
        let start = text.len();
        match piece {
            AuditSpan::Text(words) => text.push_str(words),
            AuditSpan::Bold("") => {}
            AuditSpan::Bold(words) => text.push_str(words),
            AuditSpan::Time(seconds) => text.push_str(&clock::calendar(seconds, now, twelve_hour)),
        }
        if !matches!(piece, AuditSpan::Text(_)) && text.len() > start {
            marks.push((start..text.len(), bold));
        }
    }
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(size))
        .text_color(ink)
        .child(StyledText::new(text).with_highlights(marks))
        .into_any_element()
}
