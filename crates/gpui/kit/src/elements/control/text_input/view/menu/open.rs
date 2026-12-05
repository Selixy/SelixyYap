use gpui::{Context, MouseDownEvent, ParentElement, Window};

use super::items::menu;
use crate::{Popout, TextInput};

impl TextInput {
    pub(crate) fn close_menu(&mut self, cx: &mut Context<'_, Self>) -> bool {
        let opened = self.menu_at.take().is_some();
        if opened {
            cx.notify();
        }
        opened
    }
}

pub(in crate::elements::control::text_input::view) fn press_right(
    input: &mut TextInput,
    event: &MouseDownEvent,
    window: &mut Window,
    cx: &mut Context<'_, TextInput>,
) {
    if input.menu.is_none() {
        return;
    }
    window.focus(&input.focus);
    input.menu_at = Some(event.position);
    cx.notify();
}

pub(in crate::elements::control::text_input::view) fn popup(
    input: &TextInput,
    cx: &mut Context<'_, TextInput>,
) -> Option<Popout> {
    let (labels, at) = input.menu.as_ref().zip(input.menu_at)?;
    let this = cx.weak_entity();
    let popout = Popout::new("text-menu", at)
        .on_dismiss(move |_, cx| {
            this.update(cx, |input, cx| input.close_menu(cx)).ok();
        })
        .child(menu(input, labels, cx));
    Some(popout)
}
