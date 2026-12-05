use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, linear_color_stop,
    linear_gradient, prelude::FluentBuilder, px, relative,
};

use crate::{Glyph, Icon, Listener, color, metrics, rgb_color, theme};

const GROUND_FROM: u32 = 0x0016_0924;
const GROUND_TO: u32 = 0x0037_0A41;
const FILL_FROM: u32 = 0x00FF_4CD2;
const FILL_FROM_OPACITY: f32 = 0.4;
const FILL_TO_OPACITY: f32 = 0.1;
const FILL_ANGLE: f32 = 90.0;

#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    fraction: f32,
    title: SharedString,
    value: SharedString,
    click: Option<Listener<ClickEvent>>,
}

impl ProgressBar {
    pub fn new(id: impl Into<ElementId>, fraction: f32) -> Self {
        Self {
            id: id.into(),
            fraction: fraction.clamp(0.0, 1.0),
            title: SharedString::default(),
            value: SharedString::default(),
            click: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let ink = color(colors.text);
        let inset = metrics::PROGRESS_BAR_FILL_INSET;
        let ground = linear_gradient(
            metrics::PROGRESS_BAR_ANGLE,
            linear_color_stop(rgb_color(GROUND_FROM), 0.0),
            linear_color_stop(rgb_color(GROUND_TO), 1.0),
        );
        let fill_from = rgb_color(FILL_FROM).opacity(FILL_FROM_OPACITY);
        let fill = linear_gradient(
            FILL_ANGLE,
            linear_color_stop(fill_from, 0.0),
            linear_color_stop(rgb_color(FILL_FROM).opacity(FILL_TO_OPACITY), 1.0),
        );
        let fill = div()
            .absolute()
            .left_0()
            .top(px(inset))
            .bottom(px(inset))
            .w(relative(self.fraction))
            .child(div().size_full().mx(px(inset)).rounded_full().bg(fill));
        let value = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .child(
                div()
                    .opacity(metrics::PROGRESS_BAR_VALUE_OPACITY)
                    .child(self.value),
            )
            .child(
                Glyph::new(Icon::ChevronRight)
                    .size(metrics::TIME_TEXT_SIZE)
                    .color(ink.opacity(metrics::PROGRESS_BAR_VALUE_OPACITY)),
            );
        let pill = div()
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .h(px(metrics::PROGRESS_BAR_HEIGHT))
            .px(px(metrics::SPACE_XS))
            .rounded_full()
            .border_1()
            .border_color(color(colors.muted).opacity(metrics::PROGRESS_BAR_BORDER_OPACITY))
            .bg(ground)
            .text_color(ink)
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .child(fill)
            .child(div().relative().child(self.title))
            .child(div().relative().child(value));
        div()
            .id(self.id)
            .mx(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_XXS))
            .pt(px(metrics::SPACE_XXS))
            .pb(px(metrics::PROGRESS_BAR_BOTTOM))
            .child(pill)
            .when_some(self.click, |bar, click| {
                bar.cursor_pointer()
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
    }
}
