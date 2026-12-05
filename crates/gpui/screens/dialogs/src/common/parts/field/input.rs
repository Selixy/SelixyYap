use gpui::{App, AppContext, ClickEvent, Context, Entity, SharedString, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{TextInput, TextInputEvent};

use crate::common::{Answer, Dialog, Host};

#[derive(Clone, Copy)]
pub(crate) enum FieldShape {
    Line,
    Lines(usize),
    Bare,
}

pub(crate) fn change<D: Dialog>(
    host: &mut Host<D>,
    change: impl FnOnce(&mut D) -> Option<Action>,
    cx: &mut Context<'_, Host<D>>,
) {
    match host.shown().and_then(change) {
        Some(action) => host.send(action, cx),
        None => cx.notify(),
    }
}

pub(crate) fn clicked<D: Dialog>(
    pressed: impl Fn(&mut D) -> Option<Action> + 'static,
    cx: &Context<'_, Host<D>>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |host, _, _, cx| change(host, &pressed, cx))
}

pub(crate) fn field<D: Dialog>(
    (placeholder, shape): (impl Into<SharedString>, FieldShape),
    initial: &str,
    typed: impl Fn(&mut D, String) -> Option<Action> + 'static,
    cx: &mut Context<'_, Host<D>>,
) -> Entity<TextInput> {
    let input = cx.new(|cx| {
        let input = TextInput::new(cx).sunken().placeholder(placeholder);
        let mut input = match shape {
            FieldShape::Line => input,
            FieldShape::Lines(lines) => input.multiline(lines),
            FieldShape::Bare => input.bare(),
        };
        input.set_text(initial, cx);
        input
    });
    cx.subscribe(&input, move |host, input, event, cx| match event {
        TextInputEvent::Changed => {
            let text = input.read(cx).text().to_owned();
            change(host, |dialog| typed(dialog, text), cx);
        }
        TextInputEvent::Submitted => host.answer(Answer::Submit, cx),
        TextInputEvent::Cancelled => {}
    })
    .detach();
    input
}
