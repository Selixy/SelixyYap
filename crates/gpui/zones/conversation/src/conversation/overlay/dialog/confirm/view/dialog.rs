use gpui::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Window,
    deferred, div,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::Modal;
use selixyyap_gpui_session::Session;

use super::{buttons::button, preview::preview};
use crate::conversation::overlay::{
    common::{ENTER, ESCAPE},
    dialog::confirm::ConfirmDelete,
};

const LAYER: usize = 1;

impl ConfirmDelete {
    fn pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        let delete = match event.keystroke.key.as_str() {
            ENTER => true,
            ESCAPE => false,
            _ => return,
        };
        cx.stop_propagation();
        self.answer(delete, cx);
    }
}

impl Render for ConfirmDelete {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(item) = self.asked.clone() else {
            return div();
        };
        Session::sync_later(&self.session, window);
        let this = cx.weak_entity();
        let modal = Modal::new("confirm-delete")
            .title(tr("common.delete_message"))
            .subtitle(tr("dialogs.are_you_sure_you_want_to_delete_this_mes"))
            .on_dismiss(move |_, cx| {
                this.update(cx, |confirm, cx| confirm.answer(false, cx))
                    .ok();
            })
            .children(preview(&self.session, &item, cx))
            .footer(button(false, cx))
            .footer(button(true, cx));
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::pressed))
            .child(deferred(modal).with_priority(LAYER))
    }
}
