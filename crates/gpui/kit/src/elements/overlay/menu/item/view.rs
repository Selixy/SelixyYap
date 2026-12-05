use gpui::{
    App, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use selixyyap_theme::{
    backdrop::{ACTIVE_WASH, Rgba, WASH},
    theme::Colour,
};

use super::{
    MenuItem,
    marks::{GROUP, Tone, trailing},
};
use crate::{Glyph, RichText, color, danger_text_color, danger_wash_color, metrics, theme};

struct Shape {
    line: f32,
    radius: f32,
    icon: f32,
}

const MENU: Shape = Shape {
    line: metrics::SMALL_LINE_HEIGHT,
    radius: metrics::MENU_ITEM_RADIUS,
    icon: metrics::ICON_MEDIUM,
};

const OVERLAY: Shape = Shape {
    line: metrics::TINY_LINE_HEIGHT,
    radius: metrics::RADIUS_SM,
    icon: metrics::ICON_SMALL,
};

fn texts(label: SharedString, sublabel: Option<SharedString>, muted: Hsla) -> Div {
    let under = sublabel.map(|sublabel| {
        div()
            .mt(px(metrics::MENU_SUBLABEL_GAP))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .text_color(muted)
            .child(sublabel)
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(div().truncate().child(RichText::new(label)))
        .children(under)
}

impl RenderOnce for MenuItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let muted = color(theme.muted);
        let shape = if self.overlay { &OVERLAY } else { &MENU };
        let (ink, lit) = if self.danger {
            (danger_text_color(cx), danger_wash_color(cx))
        } else if self.overlay {
            let wash: Colour = Rgba {
                a: ACTIVE_WASH,
                ..WASH
            }
            .into();
            (color(theme.secondary), color(wash))
        } else {
            (color(theme.text), color(theme.hover))
        };
        let lit_ink = if self.overlay { color(theme.text) } else { ink };
        let icon_ink = if self.danger {
            ink
        } else {
            color(theme.secondary)
        };
        let tone = Tone {
            muted,
            lit: lit_ink,
            check: if self.danger {
                ink
            } else {
                color(theme.on_accent)
            },
            check_lit: if self.danger { ink } else { color(theme.accent) },
        };
        let marks = trailing(&self, &tone, shape.icon, cx);
        let own = self.icon.map(|own| {
            Glyph::new(own)
                .size(shape.icon)
                .color(icon_ink)
                .group_hover(GROUP, lit_ink)
        });
        let leading = self.leading;
        let click = self.click.filter(|_| !self.disabled);
        let dismiss = self.dismiss;
        div()
            .id(self.id)
            .group(GROUP)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_XS))
            .py(px(metrics::MENU_ITEM_PADDING))
            .rounded(px(shape.radius))
            .text_color(ink)
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(shape.line))
            .font_weight(FontWeight::MEDIUM)
            .when(self.disabled, |row| row.opacity(metrics::DISABLED_OPACITY))
            .when(!self.disabled, |row| {
                row.cursor_pointer()
                    .hover(move |style| style.bg(lit).text_color(lit_ink))
            })
            .children(own)
            .children(leading)
            .child(texts(self.label, self.sublabel, muted))
            .children(self.shortcut.map(|shortcut| {
                div()
                    .flex_none()
                    .ml(px(metrics::SPACE_XS))
                    .text_color(muted)
                    .child(shortcut)
            }))
            .children(marks)
            .when_some(self.hover, |row, hover| {
                row.on_hover(move |over, window, cx| hover(over, window, cx))
            })
            .when_some(click, |row, click| {
                row.on_click(move |event, window, cx| {
                    click(event, window, cx);
                    if let Some(dismiss) = &dismiss {
                        dismiss(window, cx);
                    }
                })
            })
    }
}
