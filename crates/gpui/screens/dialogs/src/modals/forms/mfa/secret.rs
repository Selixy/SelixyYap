use gpui::{Context, Div, Entity, ParentElement, SharedString, Styled, div, px, transparent_black};
use selixyyap_core::{
    application::{Action, MfaPrompt},
    chat::MfaMethod,
};
use selixyyap_dialogs::mfa_words;
use selixyyap_gpui_kit::{TextInput, color, metrics, theme};

use super::Mfa;
use crate::common::{FieldShape, Host, field};

const HIDDEN: &str = "\u{2022}";

pub(super) fn code_field(
    prompt: Option<&MfaPrompt>,
    cx: &mut Context<'_, Host<Mfa>>,
) -> Entity<TextInput> {
    let placeholder = prompt.map_or("", |prompt| mfa_words(prompt).1);
    let secret = prompt.is_some_and(|prompt| prompt.method == Some(MfaMethod::Password));
    let shape = if secret {
        FieldShape::Bare
    } else {
        FieldShape::Line
    };
    let initial = prompt.map_or("", |prompt| prompt.code.as_str());
    let typed = |_: &mut Mfa, code| Some(Action::WriteMfa(code));
    field((placeholder, shape), initial, typed, cx)
}

pub(super) fn hidden(input: &Entity<TextInput>, typed: usize, cx: &Context<'_, Host<Mfa>>) -> Div {
    let colors = theme(cx);
    let mask = div()
        .absolute()
        .left(px(metrics::SPACE_SM))
        .child(SharedString::from(HIDDEN.repeat(typed)));
    div()
        .relative()
        .flex()
        .items_center()
        .w_full()
        .h(px(metrics::FIELD_MIN_HEIGHT))
        .px(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(colors.outline_field))
        .bg(color(colors.field))
        .child(mask)
        .child(
            div()
                .w_full()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(transparent_black())
                .child(input.clone()),
        )
}
