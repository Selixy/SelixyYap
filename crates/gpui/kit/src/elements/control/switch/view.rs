use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};

use super::Switch;
use crate::{color, input_ground_color, metrics, switch_edge_color, theme};

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let track = if self.on {
            color(theme.accent)
        } else {
            input_ground_color()
        };
        let next = !self.on;
        let toggle = self.toggle.filter(|_| !self.disabled);
        let thumb = div()
            .size(px(metrics::SWITCH_THUMB))
            .rounded_full()
            .bg(color(theme.on_accent));
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .w(px(metrics::SWITCH_WIDTH))
            .h(px(metrics::SWITCH_HEIGHT))
            .pl(px(metrics::SWITCH_THUMB_LEAD))
            .pr(px(metrics::SWITCH_THUMB_TRAIL))
            .rounded_full()
            .border(px(metrics::BORDER))
            .border_color(switch_edge_color(self.on))
            .bg(track)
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
