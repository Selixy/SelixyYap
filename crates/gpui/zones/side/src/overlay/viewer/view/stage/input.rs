use gpui::{Context, KeyDownEvent, ScrollWheelEvent, Window, px};

use crate::overlay::{
    escapes,
    viewer::state::{Kind, Viewer},
};

const WHEEL_LINE: f32 = 100.0 / 3.0;

impl Viewer {
    pub(in crate::overlay::viewer::view) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let kind = self.shown.as_ref().map(|shown| shown.kind);
        match event.keystroke.key.as_str() {
            _ if escapes(event) => self.close(window, cx),
            "left" => self.step(-1, window, cx),
            "right" => self.step(1, window, cx),
            "space" if kind == Some(Kind::Picture) => self.step(1, window, cx),
            "space" => self.toggle(window, cx),
            _ => {}
        }
        cx.stop_propagation();
    }

    pub(in crate::overlay::viewer::view) fn wheel(
        &mut self,
        event: &ScrollWheelEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        cx.stop_propagation();
        if event.modifiers.control {
            return;
        }
        let delta = event.delta.pixel_delta(px(WHEEL_LINE));
        let delta = (f32::from(delta.x), f32::from(delta.y));
        if self.zoom.pan(delta, self.fitted, window) {
            cx.notify();
        }
    }
}
