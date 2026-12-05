use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::{NavItem, NavSub};
use crate::{Glyph, RichText, color, metrics, theme};

impl RenderOnce for NavItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let ink = color(if self.danger {
            theme.danger
        } else if self.selected {
            theme.text
        } else {
            theme.secondary
        });
        let (active, hover, text) = (color(theme.active), color(theme.row_hover), theme.text);
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .min_h(px(metrics::NAV_ITEM_HEIGHT))
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::NAV_LINE_HEIGHT))
            .text_color(ink)
            .when(self.selected, |row| row.bg(active))
            .when(!self.selected, |row| {
                row.hover(move |style| style.bg(hover).text_color(color(text)))
            })
            .when(self.click.is_some(), |row| row.cursor_pointer())
            .children(
                self.icon
                    .map(|icon| Glyph::new(icon).size(metrics::ICON_MEDIUM).color(ink)),
            )
            .child(div().flex_1().min_w_0().child(RichText::new(self.label)))
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
    }
}

impl RenderOnce for NavSub {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        row(self, cx, true)
    }
}

pub(super) fn row(sub: NavSub, cx: &App, rule: bool) -> Stateful<Div> {
    let theme = theme(cx);
    let (ink, line) = if sub.selected {
        (color(theme.text), color(theme.text))
    } else {
        (color(theme.secondary), color(theme.line))
    };
    let text = theme.text;
    div()
        .id(sub.id)
        .flex()
        .items_center()
        .w_full()
        .min_h(px(metrics::NAV_ITEM_HEIGHT))
        .when(rule, |row| {
            row.pl(px(metrics::NAV_SUB_TEXT_INSET))
                .border_l(px(metrics::NAV_SUB_RULE))
                .border_color(line)
        })
        .when(!rule, |row| {
            row.pl(px(metrics::NAV_SUB_TEXT_INSET + metrics::NAV_SUB_RULE))
        })
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::NORMAL)
        .text_color(ink)
        .when(!sub.selected, |row| {
            row.hover(move |style| style.text_color(color(text)))
        })
        .when(sub.click.is_some(), |row| row.cursor_pointer())
        .child(div().min_w_0().child(sub.label))
        .when_some(sub.click, |row, click| {
            row.on_click(move |event, window, cx| click(event, window, cx))
        })
}
