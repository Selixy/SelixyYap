use gpui::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Popout, metrics};

use super::{entry::entries, quick::quick};
use crate::conversation::overlay::{
    common::ESCAPE,
    menu::{Choices, MessageMenu},
};

impl MessageMenu {
    fn pressed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<'_, Self>) {
        if event.keystroke.key == ESCAPE {
            cx.stop_propagation();
            self.close(window, cx);
        }
    }
}

impl Render for MessageMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let shown = self.open.as_ref().and_then(|open| {
            let app = self.session.read(cx).app();
            let choices = Choices::of(app, &open.item)?;
            Some((open.position, choices))
        });
        let Some((position, choices)) = shown else {
            return div();
        };
        let session = self.session.clone();
        let body = div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::pressed))
            .flex()
            .flex_col()
            .min_w(px(metrics::MENU_MIN_WIDTH))
            .when(choices.reacts, |body| body.child(quick(&session, cx)))
            .child(entries(&choices.rows, cx));
        let this = cx.weak_entity();
        let popout = Popout::new("message-menu", position)
            .on_dismiss(move |window, cx| {
                this.update(cx, |menu, cx| menu.close(window, cx)).ok();
            })
            .child(body);
        div().child(popout)
    }
}
