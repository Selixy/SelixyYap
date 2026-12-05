// A radio option as Discord's channel type list draws it: ring, icon, label and description.
use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, Listener, color, metrics, theme};

const RING: f32 = 20.0;
const DOT: f32 = 10.0;
const RING_BORDER: f32 = 2.0;

#[derive(IntoElement)]
pub(crate) struct Radio {
    id: ElementId,
    icon: Icon,
    label: SharedString,
    detail: SharedString,
    on: bool,
    click: Option<Listener<ClickEvent>>,
}

impl Radio {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        icon: Icon,
        label: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            detail: detail.into(),
            on: false,
            click: None,
        }
    }

    pub(crate) fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub(crate) fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}

impl RenderOnce for Radio {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let edge = if self.on { colors.accent } else { colors.muted };
        let ring = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(RING))
            .rounded_full()
            .border(px(RING_BORDER))
            .border_color(color(edge))
            .when(self.on, |ring| {
                ring.child(div().size(px(DOT)).rounded_full().bg(color(colors.accent)))
            });
        let title = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::NAV_LINE_HEIGHT))
            .child(
                Glyph::new(self.icon)
                    .size(metrics::ICON_MEDIUM)
                    .color(color(colors.secondary)),
            )
            .child(self.label);
        let detail = div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .text_color(color(colors.secondary))
            .child(self.detail);
        div()
            .id(self.id)
            .flex()
            .items_start()
            .gap(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XXS))
            .cursor_pointer()
            .child(ring)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(metrics::SPACE_XXS))
                    .child(title)
                    .child(detail),
            )
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
    }
}
