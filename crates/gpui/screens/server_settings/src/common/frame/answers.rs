use gpui::{App, ClickEvent, SharedString, Window};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonKind, Modal};

use crate::common::button;

pub(crate) fn answers<C, A>(
    modal: Modal,
    cancel: Option<C>,
    (label, kind, confirm): (SharedString, ButtonKind, Option<A>),
) -> Modal
where
    C: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    A: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    modal
        .footer(button(
            "answer-cancel",
            tr("common.cancel"),
            ButtonKind::Secondary,
            cancel,
        ))
        .footer(button("answer-confirm", label, kind, confirm))
}
