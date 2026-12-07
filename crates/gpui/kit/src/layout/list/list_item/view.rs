use gpui::{
    AnyElement, App, Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Refineable, RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div, prelude::FluentBuilder, px,
};

use super::{ListInks, ListItem};
use crate::{Theme, color, dwell, metrics, strong_text, theme};

impl Styled for ListItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn texts(label: Option<AnyElement>, sublabel: Option<AnyElement>) -> Div {
    let under = sublabel.map(|sublabel| {
        div()
            .truncate()
            .mt(px(-metrics::LIST_SUBLABEL_OVERLAP))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .child(sublabel)
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .children(label.map(|label| {
            div()
                .truncate()
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .child(label)
        }))
        .children(under)
}

fn unread_pill(theme: &Theme) -> Div {
    div()
        .absolute()
        .left(px(-metrics::SPACE_XS))
        .top_1_2()
        .mt(px(-metrics::UNREAD_PILL_HEIGHT / 2.))
        .w(px(metrics::UNREAD_PILL_WIDTH))
        .h(px(metrics::UNREAD_PILL_HEIGHT))
        .rounded_r(px(metrics::UNREAD_PILL_WIDTH))
        .bg(color(theme.text))
}

impl RenderOnce for ListItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let lit = self.selected || self.unread;
        let (active, hover) = (color(theme.active), color(theme.row_hover));
        let (text, strong) = (color(theme.text), color(strong_text(cx)));
        let weight = if self.unread {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        };
        let over = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let hovered = *over.read(cx);
        let inks = self.inks.unwrap_or(ListInks {
            idle: color(theme.muted),
            hover: strong,
            lit: text,
        });
        let ink = match (lit, hovered) {
            (true, _) => inks.lit,
            (false, true) => inks.hover,
            (false, false) => inks.idle,
        };
        let height = if self.sublabel.is_some() {
            metrics::LIST_ITEM_TALL_HEIGHT
        } else {
            metrics::LIST_ITEM_HEIGHT
        };
        let group = SharedString::from(self.id.to_string());
        let selected = self.selected;
        let place = group.clone();
        let dwelt = self.dwell.clone();
        let mut row = div()
            .id(self.id.clone())
            .group(group.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .mx(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XS))
            .min_h(px(height))
            .rounded(px(metrics::RADIUS_SM))
            .when(self.muted && !lit, |row| {
                row.opacity(metrics::MUTED_OPACITY)
            })
            .when(self.selected, |row| row.bg(active))
            .when(self.click.is_some(), |row| row.cursor_pointer())
            .when(!self.selected, |row| {
                row.hover(move |style| style.bg(hover))
            })
            .when(self.unread, |row| row.child(unread_pill(&theme)))
            .children(self.leading)
            .child(texts(self.label, self.sublabel))
            .children(self.trailing)
            .when_some(self.hover_trailing, |row, tools| {
                row.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .when(!selected, |tools| {
                            tools
                                .invisible()
                                .group_hover(group, |style| style.visible())
                        })
                        .child(tools),
                )
            })
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .on_hover(move |entered, _, cx| {
                over.update(cx, |state, cx| {
                    if *state != *entered {
                        *state = *entered;
                        cx.notify();
                    }
                });
                if let Some(dwelt) = dwelt.clone() {
                    dwell(cx, place.clone(), *entered, move |cx| dwelt(cx));
                }
            })
            .when_some(self.context_menu, |row, open| {
                row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    open(event, window, cx);
                })
            });
        row.style().refine(&self.style);
        row.text_color(ink).font_weight(weight)
    }
}
