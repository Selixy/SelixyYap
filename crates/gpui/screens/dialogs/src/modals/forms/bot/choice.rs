use gpui::{AnyElement, Context, ElementId, IntoElement, ParentElement};
use selixyyap_core::application::{Action, ModalField};
use selixyyap_dialogs::{RADIO_GROUP, required_label, select_summary};
use selixyyap_gpui_kit::{Button, ButtonKind, Icon};

use super::Bot;
use crate::common::{Check, Host, clicked, stack};

const CHOICES_PER_FIELD: usize = 1000;

fn set(
    index: usize,
    value: String,
    cx: &Context<'_, Host<Bot>>,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
    let picked = move |_: &mut Bot| {
        let value = value.clone();
        Some(Action::SetModalField { index, value })
    };
    clicked(picked, cx)
}

pub(super) fn marks(index: usize, asked: &ModalField, cx: &Context<'_, Host<Bot>>) -> AnyElement {
    let round = asked.kind == RADIO_GROUP;
    let choices = asked.options.iter().enumerate().map(|(place, option)| {
        let id = ElementId::from(("bot-mark", index * CHOICES_PER_FIELD + place));
        let on = asked.values.contains(&option.value);
        Check::new(id, option.label.clone(), on)
            .round(round)
            .detail(&option.description)
            .on_click(set(index, option.value.clone(), cx))
    });
    stack().children(choices).into_any_element()
}

pub(super) fn checkbox(
    index: usize,
    asked: &ModalField,
    cx: &Context<'_, Host<Bot>>,
) -> AnyElement {
    let id = ElementId::from(("bot-check", index));
    let label = required_label(&asked.label, asked.required);
    Check::new(id, label, asked.checked)
        .detail(&asked.description)
        .on_click(set(index, String::new(), cx))
        .into_any_element()
}

pub(super) fn select_box(
    index: usize,
    asked: &ModalField,
    saving: bool,
    cx: &Context<'_, Host<Bot>>,
) -> AnyElement {
    let (words, _) = select_summary(asked);
    let open = move |_: &mut Bot| Some(Action::OpenModalSelect(index));
    Button::new(ElementId::from(("bot-select", index)), words)
        .kind(ButtonKind::Secondary)
        .icon(Icon::ChevronDown)
        .disabled(saving)
        .on_click(clicked(open, cx))
        .into_any_element()
}
