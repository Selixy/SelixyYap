use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::place_above;
use crate::{arrow, color, floating_shadow, metrics, theme};

#[derive(IntoElement)]
pub struct HoverTip {
    id: ElementId,
    label: SharedString,
    child: AnyElement,
    wrap: Option<f32>,
}

impl HoverTip {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            child: child.into_any_element(),
            wrap: None,
        }
    }

    pub fn wrapped(mut self, width: f32) -> Self {
        self.wrap = Some(width);
        self
    }
}

pub fn pointed_bubble(words: Div, width: f32, cx: &App) -> Div {
    let theme = theme(cx);
    let ground = color(theme.tooltip);
    let body = div()
        .max_w(px(width))
        .px(px(metrics::SPACE_SM - metrics::BORDER))
        .py(px(metrics::SPACE_XS - metrics::BORDER))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .border_1()
        .border_color(color(theme.muted).opacity(metrics::TOOLTIP_RING_ALPHA))
        .shadow(floating_shadow())
        .text_color(color(theme.text))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(words);
    div().flex().flex_col().items_center().child(body).child(
        div()
            .mt(px(-metrics::HOVER_TIP_CARET_OVERLAP))
            .child(arrow(ground)),
    )
}

fn bubble(label: SharedString, wrap: Option<f32>, cx: &App) -> Div {
    let words = div()
        .font_weight(FontWeight::MEDIUM)
        .child(label);
    let words = match wrap {
        Some(width) => words.w(px(width - metrics::SPACE_SM * 2.0)).text_center(),
        None => words.whitespace_nowrap(),
    };
    pointed_bubble(words, wrap.unwrap_or(metrics::TOOLTIP_MAX_WIDTH), cx)
}

impl RenderOnce for HoverTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let over = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let shown = *over.read(cx);
        let label = self.label;
        let wrap = self.wrap;
        let tip = shown.then(|| place_above(bubble(label, wrap, cx), metrics::HOVER_TIP_GAP));
        let pressed = over.clone();
        div()
            .id(self.id)
            .relative()
            .on_hover(move |hovered, _, cx| {
                over.update(cx, |over, cx| {
                    *over = *hovered;
                    cx.notify();
                });
            })
            .when(wrap.is_some(), |tip| {
                tip.capture_any_mouse_down(move |_, _, cx| {
                    pressed.update(cx, |over, cx| {
                        *over = false;
                        cx.notify();
                    });
                })
            })
            .child(self.child)
            .when_some(tip, ParentElement::child)
    }
}
