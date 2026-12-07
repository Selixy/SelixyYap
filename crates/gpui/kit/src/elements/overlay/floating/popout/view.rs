use gpui::{
    AnchoredPositionMode, AnyElement, App, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Window, anchored, deferred, div, prelude::FluentBuilder, px,
};

use super::Popout;
use crate::floating_surface;

impl ParentElement for Popout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Popout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let surface = if self.bare {
            div()
        } else {
            floating_surface(cx)
        };
        let surface = surface
            .id(self.id)
            .occlude()
            .children(self.content)
            .when_some(self.dismiss, |surface, dismiss| {
                surface.on_mouse_down_out(move |event, window, cx| {
                    dismiss(window, cx);
                    if event.button == MouseButton::Left {
                        cx.stop_propagation();
                    }
                })
            });
        let mode = if self.local {
            AnchoredPositionMode::Local
        } else {
            AnchoredPositionMode::Window
        };
        deferred(
            anchored()
                .position_mode(mode)
                .position(self.position)
                .anchor(self.anchor)
                .snap_to_window_with_margin(px(self.margin))
                .child(surface),
        )
        .with_priority(self.priority)
    }
}
