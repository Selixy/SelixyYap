use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Render, ScrollWheelEvent, Styled, Window, anchored, black, deferred, div, point, px,
};
use selixyyap_core::zoom::{KeyPlace, Step, key_step};
use selixyyap_gpui_session::Session;

use crate::overlay::{
    escapes,
    viewer::state::{Kind, Viewer},
};

const DIM_OPACITY: f32 = 0.9;
const ABOVE: usize = 2;

impl Viewer {
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<'_, Self>) {
        let key = event.keystroke.key.as_str();
        match key {
            _ if escapes(event) => self.close(window, cx),
            "left" => self.step(-1, window, cx),
            "right" => self.step(1, window, cx),
            "space" => self.toggle(window, cx),
            _ => {
                if let Some(step) = key_step(Some(key), KeyPlace::Other) {
                    self.zoom.step(step);
                    cx.notify();
                }
            }
        }
        cx.stop_propagation();
    }

    fn wheel(&mut self, event: &ScrollWheelEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        cx.stop_propagation();
        let up = event.delta.pixel_delta(px(1.0)).y;
        if up != px(0.0) {
            let step = if up > px(0.0) { Step::In } else { Step::Out };
            self.zoom.step(step);
            cx.notify();
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let session = self.session.clone();
        let current = self.shown.clone().and_then(|shown| {
            let message = session.read(cx).state().message(&shown.item)?;
            Some((shown, message))
        });
        let Some((shown, message)) = current else {
            return div().absolute().into_any_element();
        };
        Session::sync_later(&self.session, window);
        let body: AnyElement = match shown.kind {
            Kind::Picture => self.picture(&shown, message, window, cx),
            Kind::Video => self.video(&shown, message, window, cx),
            Kind::Voice => self.voice(&shown, message, cx),
            Kind::File => self.file(&shown, message, cx),
        };
        let viewport = window.viewport_size();
        let close = cx.listener(|viewer, _, window, cx| viewer.close(window, cx));
        let drag = cx.listener(|viewer, event: &gpui::MouseMoveEvent, _, cx| {
            if viewer.zoom.drag(event.position) {
                cx.notify();
            }
        });
        let release = cx.listener(|viewer, _, _, cx| {
            if viewer.zoom.release() {
                cx.notify();
            }
        });
        let backdrop = div()
            .id("viewer")
            .track_focus(self.hold.handle())
            .on_key_down(cx.listener(Self::key))
            .occlude()
            .relative()
            .overflow_hidden()
            .w(viewport.width)
            .h(viewport.height)
            .bg(black().opacity(DIM_OPACITY))
            .on_mouse_down(MouseButton::Left, close)
            .on_mouse_move(drag)
            .on_mouse_up(MouseButton::Left, release)
            .on_scroll_wheel(cx.listener(Self::wheel))
            .child(body)
            .child(self.bar(&shown, message, cx))
            .children(self.steps(&shown, message, cx).into_iter().flatten());
        let overlay = anchored().position(point(px(0.0), px(0.0))).child(backdrop);
        deferred(overlay).with_priority(ABOVE).into_any_element()
    }
}
