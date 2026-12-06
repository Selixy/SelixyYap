use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::place_above;
use crate::{RichText, arrow, color, floating_shadow, metrics, theme};

#[derive(IntoElement)]
pub struct HoverTip {
    id: ElementId,
    label: SharedString,
    child: AnyElement,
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
        }
    }
}

fn bubble(label: SharedString, cx: &App) -> impl IntoElement {
    let theme = theme(cx);
    let ground = color(theme.tooltip);
    let body = div()
        .max_w(px(metrics::TOOLTIP_MAX_WIDTH))
        .px(px(metrics::SPACE_SM - metrics::BORDER))
        .py(px(metrics::SPACE_XS - metrics::BORDER))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .border_1()
        .border_color(color(theme.muted).opacity(metrics::HOVER_TIP_RING_ALPHA))
        .shadow(floating_shadow())
        .text_color(color(theme.text))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(RichText::new(label));
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(body)
        .child(div().mt(px(-metrics::HOVER_TIP_CARET_OVERLAP)).child(arrow(ground)))
}

impl RenderOnce for HoverTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let over = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let shown = *over.read(cx);
        let label = self.label;
        let tip = shown.then(|| place_above(bubble(label, cx), metrics::HOVER_TIP_GAP));
        div()
            .id(self.id)
            .relative()
            .on_hover(move |hovered, _, cx| {
                over.update(cx, |over, cx| {
                    *over = *hovered;
                    cx.notify();
                });
            })
            .child(self.child)
            .when_some(tip, ParentElement::child)
    }
}
