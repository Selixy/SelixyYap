use gpui::{
    AnyElement, BoxShadow, Context, Div, IntoElement, ParentElement, Render, Styled, Window,
    div, point, px, white,
};
use selixyyap_gpui_kit::{Popout, color, metrics, popout_shadow, theme};

use super::{
    chrome::{search, tabs},
    parts::Parts,
};
use crate::conversation::overlay::picker::Picker;

const REACTION_SPARE: f32 = 6.0;
const HEADER_OVERHANG: f32 = 1.0;
const REACTION_WINDOW_MARGIN: f32 = 12.0;
const RING_OPACITY: f32 = 0.08;

fn middle(parts: Parts) -> Div {
    let Parts { rail, grid, foot } = parts;
    let column = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .children(grid),
        )
        .children(foot);
    div()
        .flex()
        .flex_1()
        .w_full()
        .min_h_0()
        .children(rail)
        .child(column)
}

fn reaction_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: white().opacity(RING_OPACITY),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(metrics::BORDER),
        },
        popout_shadow(),
    ]
}

fn reaction_frame(
    header: AnyElement,
    body: Div,
    size: (f32, f32),
    cx: &Context<'_, Picker>,
) -> Div {
    let (width, height) = size;
    let raised = color(theme(cx).raised);
    let header = div()
        .w(px(width + REACTION_SPARE + 2.0 * HEADER_OVERHANG))
        .ml(px(-HEADER_OVERHANG))
        .rounded_t(px(metrics::RADIUS_SM))
        .bg(raised)
        .child(header);
    let body = body
        .w(px(width))
        .overflow_hidden()
        .rounded_b(px(metrics::RADIUS_SM))
        .bg(raised)
        .shadow(reaction_shadow());
    div()
        .flex()
        .flex_col()
        .w(px(width + REACTION_SPARE))
        .h(px(height))
        .child(header)
        .child(body)
}

impl Render for Picker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.open.is_none() {
            return div();
        }
        self.rebuild(cx);
        let parts = self.parts(cx);
        self.shelf.sweep(window, cx);
        cx.defer_in(window, Self::ask);
        let (width, height) = self.size();
        let Some(open) = &self.open else {
            return div();
        };
        let tab = open.request.tab;
        let header = search(self, tab, cx).into_any_element();
        let this = cx.weak_entity();
        let mut position = open.request.position;
        let popout = if open.tabs {
            let body = div()
                .flex()
                .flex_col()
                .w(px(width))
                .h(px(height))
                .overflow_hidden()
                .child(tabs(tab, cx))
                .child(header)
                .child(middle(parts));
            Popout::new("expression-picker", position).child(body)
        } else {
            let lowest = window.viewport_size().height - px(REACTION_WINDOW_MARGIN + height);
            position.y = position.y.min(lowest);
            let frame = reaction_frame(header, middle(parts), (width, height), cx);
            Popout::new("expression-picker", position).bare().child(frame)
        };
        let popout = popout
            .anchor(open.request.anchor)
            .on_dismiss(move |window, cx| {
                this.update(cx, |picker, cx| picker.dismiss(window, cx))
                    .ok();
            });
        div().child(popout)
    }
}
