use std::sync::Arc;

use gpui::{AnyElement, App, Context, ElementId, Entity, IntoElement, ParentElement, SharedString};
use selixyyap_chat::{
    Surface,
    text::{Look, RichText, markdown_body},
};
use selixyyap_core::{
    application::{Action, ModalField},
    i18n::tr,
};
use selixyyap_dialogs::{
    CHECKBOX, CHECKBOX_GROUP, FILE_UPLOAD, RADIO_GROUP, TEXT_DISPLAY, TEXT_INPUT, UNSUPPORTED,
    required_label, select_field,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::{
    Bot,
    choice::{checkbox, marks, select_box},
    upload::uploads,
};
use crate::common::{FieldShape, Host, field, note, stack};

const PARAGRAPH_LINES: usize = 6;

pub(super) fn inputs(
    session: &Entity<Session>,
    cx: &mut Context<'_, Host<Bot>>,
) -> Vec<Option<Entity<TextInput>>> {
    let asked = session.read(cx).app().state.interaction_modal.as_ref();
    let fields = asked.map(|modal| modal.fields.clone()).unwrap_or_default();
    fields
        .into_iter()
        .enumerate()
        .map(|(index, asked)| {
            (asked.kind == TEXT_INPUT).then(|| {
                let shape = if asked.paragraph {
                    FieldShape::Lines(PARAGRAPH_LINES)
                } else {
                    FieldShape::Line
                };
                let typed = move |_: &mut Bot, value| Some(Action::SetModalField { index, value });
                field((asked.placeholder, shape), &asked.value, typed, cx)
            })
        })
        .collect()
}

fn label(asked: &ModalField, cx: &App) -> Option<AnyElement> {
    if asked.label.is_empty() || asked.kind == CHECKBOX {
        return None;
    }
    let words = required_label(&asked.label, asked.required);
    let description = (!asked.description.is_empty()).then(|| note(asked.description.clone(), cx));
    let words = crate::common::heading(words, cx);
    Some(
        stack()
            .child(words)
            .children(description)
            .into_any_element(),
    )
}

fn text(index: usize, source: &str, session: &Entity<Session>, cx: &App) -> AnyElement {
    let chat = Session::chat(session, Surface::Preview, cx);
    let body = Arc::new(markdown_body(source, &[]));
    let id = ElementId::from(("bot-text", index));
    RichText::new(id, body, chat, Look::message(cx)).into_any_element()
}

pub(super) fn part(
    shown: &Bot,
    (index, asked): (usize, &ModalField),
    saving: bool,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Bot>>,
) -> AnyElement {
    let control = match asked.kind {
        TEXT_DISPLAY => Some(text(index, &asked.value, session, cx)),
        UNSUPPORTED => {
            let words = SharedString::from(tr("bot_modal.selixyyap_can_t_fill_this_part_yet"));
            Some(note(words, cx).into_any_element())
        }
        TEXT_INPUT => {
            let input = shown.inputs.get(index).cloned().flatten();
            input.map(IntoElement::into_any_element)
        }
        RADIO_GROUP | CHECKBOX_GROUP => Some(marks(index, asked, cx)),
        CHECKBOX => Some(checkbox(index, asked, cx)),
        FILE_UPLOAD => Some(uploads(index, asked, saving, cx)),
        kind if select_field(kind) => Some(select_box(index, asked, saving, cx)),
        _ => None,
    };
    stack()
        .children(label(asked, cx))
        .children(control)
        .into_any_element()
}
