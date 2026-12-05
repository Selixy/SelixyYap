use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};

use super::Switch;
use crate::{color, metrics, theme};

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let (track, knob) = if self.on {
            (theme.accent, theme.on_accent)
        } else {
            (theme.button_default, theme.text)
        };
        let inset = (metrics::SWITCH_HEIGHT - metrics::SWITCH_THUMB) / 2.0;
        let next = !self.on;
        let toggle = self.toggle.filter(|_| !self.disabled);
        let thumb = div()
            .size(px(metrics::SWITCH_THUMB))
            .rounded_full()
            .bg(color(knob));
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .w(px(metrics::SWITCH_WIDTH))
            .h(px(metrics::SWITCH_HEIGHT))
            .px(px(inset))
            .rounded_full()
            .bg(color(track))
            .when(self.on, Styled::justify_end)
            .when(self.disabled, |switch| {
                switch.opacity(metrics::DISABLED_OPACITY)
            })
            .when(!self.disabled, Styled::cursor_pointer)
            .child(thumb)
            .when_some(toggle, |switch, toggle| {
                switch.on_click(move |_, window, cx| toggle(&next, window, cx))
            })
    }
}
