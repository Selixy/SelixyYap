use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

use super::{NavSub, view::row};
use crate::{color, metrics, theme};

const TRACK_TOP: f32 = (metrics::NAV_ITEM_HEIGHT - metrics::NAV_LINE_HEIGHT) / 2.0;

#[derive(IntoElement)]
pub struct NavRail {
    subs: Vec<NavSub>,
}

impl NavRail {
    pub fn new(subs: Vec<NavSub>) -> Self {
        Self { subs }
    }
}

impl RenderOnce for NavRail {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let count = self.subs.len();
        let selected = self.subs.iter().position(|sub| sub.is_selected());
        let track = (count.saturating_sub(1) as f32) * metrics::NAV_ITEM_HEIGHT
            + metrics::NAV_LINE_HEIGHT;
        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(TRACK_TOP))
                    .w(px(metrics::NAV_SUB_RULE))
                    .h(px(track))
                    .bg(color(theme.line)),
            )
            .children(selected.map(|index| {
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(TRACK_TOP + index as f32 * metrics::NAV_ITEM_HEIGHT))
                    .w(px(metrics::NAV_SUB_RULE))
                    .h(px(metrics::NAV_LINE_HEIGHT))
                    .bg(color(theme.text))
            }))
            .children(self.subs.into_iter().map(|sub| row(sub, cx, false)))
    }
}
