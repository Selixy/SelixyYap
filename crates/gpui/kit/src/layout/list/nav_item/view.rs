use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::{NavItem, NavSub};
use crate::{Glyph, Icon, color, danger_text_color, metrics, nav_active_color, theme};

pub(super) const ROW_PAD: f32 = (metrics::NAV_ITEM_HEIGHT - metrics::NAV_LINE_HEIGHT) / 2.0;

impl NavItem {
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let ink = if self.danger {
            danger_text_color(cx)
        } else if self.selected {
            color(theme.text)
        } else {
            color(theme.secondary)
        };
        let icon_ink = if self.danger || self.selected {
            ink
        } else {
            color(theme.muted)
        };
        let (active, hover, text) = (nav_active_color(cx), color(theme.row_hover), theme.text);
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
                    .map(|icon| Glyph::new(icon).size(metrics::ICON_MEDIUM).color(icon_ink)),
            )
            .child(
                div()
                    .min_w_0()
                    .when(!self.external, |label| label.flex_1())
                    .when(self.external, |label| label.flex_none())
                    .child(self.label),
            )
            .when(self.external, |row| {
                let arrow = Glyph::new(Icon::ExternalLink)
                    .size(metrics::ICON_SMALL)
                    .color(ink);
                row.child(div().ml(px(-metrics::SPACE_XXS)).child(arrow))
            })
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
        .py(px(ROW_PAD))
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
