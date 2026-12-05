use gpui::{Context, KeyDownEvent, Window};
use selixyyap_core::application::Action;

use crate::common::host::{Answer, Dialog, Host};

fn answered(event: &KeyDownEvent) -> Option<Answer> {
    let back = event.keystroke.modifiers.shift;
    Some(match event.keystroke.key.as_str() {
        "escape" => Answer::Dismiss,
        "enter" => Answer::Submit,
        "up" => Answer::Step(-1),
        "down" => Answer::Step(1),
        "tab" if back => Answer::Step(-1),
        "tab" => Answer::Step(1),
        _ => return None,
    })
}

impl<D: Dialog> Host<D> {
    pub(crate) fn answer(&mut self, answer: Answer, cx: &mut Context<'_, Self>) {
        let Some((_, dialog)) = &mut self.shown else {
            return;
        };
        let action = dialog.answer(answer, self.session.read(cx).app(), cx);
        match action {
            Some(action) => self.send(action, cx),
            None => cx.notify(),
        }
    }

    pub(crate) fn send(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
        cx.notify();
    }

    pub(crate) fn shown(&mut self) -> Option<&mut D> {
        self.shown.as_mut().map(|(_, dialog)| dialog)
    }

    pub(super) fn pressed(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(answer) = answered(event) {
            cx.stop_propagation();
            self.answer(answer, cx);
        }
    }
}
