use gpui::Styled;
use gpui::{Context, SharedString};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize};

use crate::common::clicked;
use crate::common::{Answer, Dialog, Host};

pub(crate) fn closing<D: Dialog>(
    label: impl Into<SharedString>,
    cx: &Context<'_, Host<D>>,
) -> Button {
    Button::new("dialog-close", label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .flex_1()
        .on_click(cx.listener(|host, _, _, cx| host.answer(Answer::Dismiss, cx)))
}

pub(crate) fn confirming<D: Dialog>(
    label: impl Into<SharedString>,
    kind: ButtonKind,
    enabled: bool,
    cx: &Context<'_, Host<D>>,
) -> Button {
    Button::new("dialog-confirm", label)
        .kind(kind)
        .size(ButtonSize::Lg)
        .flex_1()
        .disabled(!enabled)
        .on_click(cx.listener(|host, _, _, cx| host.answer(Answer::Submit, cx)))
}

pub(crate) fn sending<D: Dialog>(
    id: &'static str,
    label: impl Into<SharedString>,
    action: impl Fn() -> Action + 'static,
    cx: &Context<'_, Host<D>>,
) -> Button {
    Button::new(id, label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .flex_1()
        .on_click(clicked(move |_| Some(action()), cx))
}
