use gpui::{
    Context, Corner, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Window,
    div, prelude::FluentBuilder,
};
use selixyyap_gpui_kit::{Menu, Popout, metrics};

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
            Some((open.position, open.anchor, choices))
        });
        let Some((position, anchor, choices)) = shown else {
            return div();
        };
        let session = self.session.clone();
        let start =
            Menu::new("message").when(choices.reacts, |menu| menu.element(quick(&session, cx)));
        let body = div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::pressed))
            .child(entries(start, &choices.rows, cx));
        let this = cx.weak_entity();
        let margin = match anchor {
            Corner::TopLeft => metrics::FLOATING_WINDOW_MARGIN,
            _ => metrics::MESSAGE_BAR_MENU_MARGIN,
        };
        let popout = Popout::new("message-menu", position)
            .anchor(anchor)
            .margin(margin)
            .bare()
            .on_dismiss(move |window, cx| {
                this.update(cx, |menu, cx| menu.close(window, cx)).ok();
            })
            .child(body);
        div().child(popout)
    }
}
