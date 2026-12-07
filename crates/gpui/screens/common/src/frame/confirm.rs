use std::rc::Rc;

use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, Modal, ModalSize};

use crate::{Press, Ui, button, note};

pub enum Cancel {
    Common,
    Named(SharedString),
    Hidden,
}

pub struct Confirm {
    pub title: SharedString,
    pub question: SharedString,
    pub answer: SharedString,
    pub cancel: Cancel,
    pub kind: ButtonKind,
}

fn cancel_words(cancel: Cancel) -> Option<SharedString> {
    match cancel {
        Cancel::Hidden => None,
        Cancel::Common => Some(tr("common.cancel").into()),
        Cancel::Named(words) => Some(words),
    }
}

impl Confirm {
    pub fn view<S: 'static>(
        self,
        ui: Ui<'_, S>,
        yes: fn() -> Action,
        no: fn() -> Action,
    ) -> AnyElement {
        let screen = ui.handle.send(no);
        let cancel = cancel_words(self.cancel).map(|words| {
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

    pub fn answered(self, (yes, no): (Press, Press)) -> AnyElement {
        let dismiss = no.clone();
        let cancel = cancel_words(self.cancel).map(|words| {
            Button::new("confirm-no", words)
                .kind(ButtonKind::Secondary)
                .flex_1()
                .on_click(move |event, window, cx| no(event, window, cx))
        });
        let answer = Button::new("confirm-yes", self.answer)
            .kind(self.kind)
            .flex_1()
            .on_click(move |event, window, cx| yes(event, window, cx));
        let modal = Modal::new("settings-confirm")
            .size(ModalSize::Confirm)
            .title(self.title)
            .subtitle(self.question)
            .on_dismiss(move |window, cx| dismiss(&gpui::ClickEvent::default(), window, cx));
        let modal = match cancel {
            Some(cancel) => modal.footer(cancel),
            None => modal,
        };
        modal.footer(answer).into_any_element()
    }
}
