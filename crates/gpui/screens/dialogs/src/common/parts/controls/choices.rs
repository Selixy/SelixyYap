use gpui::{Context, Div, ElementId, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};

use crate::common::clicked;
use crate::common::{Dialog, Host};

pub(crate) fn choices<D: Dialog, L: Into<SharedString>>(
    id: &'static str,
    labels: impl IntoIterator<Item = L>,
    chosen: usize,
    pick: fn(&mut D, usize) -> Option<Action>,
    cx: &Context<'_, Host<D>>,
) -> Div {
    let buttons = labels.into_iter().enumerate().map(|(index, label)| {
        let kind = if index == chosen {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        Button::new(ElementId::from((id, index)), label)
            .kind(kind)
            .size(ButtonSize::Sm)
            .on_click(clicked(move |dialog| pick(dialog, index), cx))
    });
    div()
        .flex()
        .flex_wrap()
        .gap(px(metrics::SPACE_XXS))
        .children(buttons)
}
