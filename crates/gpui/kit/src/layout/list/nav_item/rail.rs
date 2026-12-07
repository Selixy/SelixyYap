use gpui::prelude::FluentBuilder;
use gpui::{App, Div, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};

use super::{
    NavSub,
    view::{ROW_PAD, row},
};
use crate::{color, metrics, theme};

#[derive(IntoElement)]
pub struct NavRail {
    subs: Vec<NavSub>,
}

impl NavRail {
    pub fn new(subs: Vec<NavSub>) -> Self {
        Self { subs }
    }
}

fn rule((first, last): (bool, bool), ink: Hsla) -> Div {
    div()
        .absolute()
        .left(px(0.))
        .top(px(if first { ROW_PAD } else { 0. }))
        .bottom(px(if last { ROW_PAD } else { 0. }))
        .w(px(metrics::NAV_SUB_RULE))
        .bg(ink)
}

impl RenderOnce for NavRail {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let last = self.subs.len().saturating_sub(1);
        let (line, mark) = (color(theme.line), color(theme.text));
        div()
            .flex()
            .flex_col()
            .w_full()
            .children(self.subs.into_iter().enumerate().map(|(index, sub)| {
                let chosen = sub.is_selected();
                row(sub, cx, false)
                    .relative()
                    .child(rule((index == 0, index == last), line))
                    .when(chosen, |row| row.child(rule((true, true), mark)))
            }))
    }
}
