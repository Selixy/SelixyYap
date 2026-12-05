use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Window, deferred, div,
};
use selixyyap_gpui_session::Session;

use crate::common::host::{Answer, Dialog, Host};

impl<D: Dialog> Render for Host<D> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some((_, dialog)) = &mut self.shown else {
            return div();
        };
        Session::sync_later(&self.session, window);
        let this = cx.weak_entity();
        let (modal, overlays) = dialog.view(&self.session, window, cx).into_modal();
        let modal = modal.on_dismiss(move |_, cx| {
            this.update(cx, |host, cx| host.answer(Answer::Dismiss, cx))
                .ok();
        });
        div()
            .track_focus(self.hold.handle())
            .on_key_down(cx.listener(Self::pressed))
            .child(deferred(modal).with_priority(D::LAYER))
            .children(overlays)
    }
}
