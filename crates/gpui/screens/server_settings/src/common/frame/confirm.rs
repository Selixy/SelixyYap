use gpui::{AnyElement, IntoElement, ParentElement, SharedString};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonKind, Modal};

use crate::common::{Ui, button, note};

pub(crate) enum Cancel {
    Common,
    Named(SharedString),
    Hidden,
}

pub(crate) struct Confirm {
    pub title: SharedString,
    pub question: SharedString,
    pub answer: SharedString,
    pub cancel: Cancel,
    pub kind: ButtonKind,
}

impl Confirm {
    pub fn view(self, ui: Ui<'_>, yes: fn() -> Action, no: fn() -> Action) -> AnyElement {
        let screen = ui.handle.send(no);
        let cancel = match self.cancel {
            Cancel::Hidden => None,
            Cancel::Common => Some(tr("common.cancel").into()),
            Cancel::Named(words) => Some(words),
        }
        .map(|words: SharedString| {
            button(
                "confirm-no",
                words,
                ButtonKind::Secondary,
                Some(ui.handle.send(no)),
            )
        });
        let answer = button(
            "confirm-yes",
            self.answer,
            self.kind,
            Some(ui.handle.send(yes)),
        );
        let modal = Modal::new("settings-confirm")
            .title(self.title)
            .on_dismiss(move |window, cx| screen(&gpui::ClickEvent::default(), window, cx))
            .child(note(ui, self.question));
        let modal = match cancel {
            Some(cancel) => modal.footer(cancel),
            None => modal,
        };
        modal.footer(answer).into_any_element()
    }
}
