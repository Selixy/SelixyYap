use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, Refineable, RenderOnce,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::IconButton;
use crate::{ButtonSize, Glyph, Tooltip, border_subtle, color, metrics, theme};

impl IconButton {
    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }

    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self.size = ButtonSize::Sm;
        self
    }
}

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let (text, hover) = (color(theme.text), color(theme.hover));
        let filled = !self.plain;
        let rest = if filled || self.hover_ground {
            color(theme.secondary)
        } else {
            color(theme.muted)
        };
        let ink = if self.danger {
            color(theme.danger)
        } else if self.selected {
            text
        } else {
            rest
        };
        let lit = if filled || self.selected || self.hover_ground {
            text
        } else {
            color(theme.secondary)
        };
        let group = SharedString::from(self.id.to_string());
        let (ink, glyph_size) = if self.secondary {
            (text, self.glyph.unwrap_or(metrics::ICON_SMALL))
        } else {
            (ink, self.glyph.unwrap_or_else(|| self.size.icon()))
        };
        let (ink, lit) = self.ink.map_or((ink, lit), |ink| (ink, ink));
        let mut glyph = Glyph::new(self.icon).size(glyph_size).color(ink);
        if !self.disabled {
            glyph = glyph.group_hover(group.clone(), lit);
        }
        let click = self.click.filter(|_| !self.disabled);
        let mut button = div()
            .id(self.id)
            .group(group)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size.height()))
            .rounded(px(self.size.radius()))
            .when(self.secondary, |button| {
                button
                    .rounded(px(metrics::RADIUS_SM))
                    .bg(color(theme.button_default))
                    .border(px(metrics::BORDER))
                    .border_color(color(border_subtle(cx)))
                    .hover(move |style| style.bg(color(theme.button_default_hover)))
            })
            .when(self.selected && filled, |button| {
                button.bg(color(theme.active))
            })
            .when(self.danger, |button| {
                button.bg(color(theme.danger).opacity(metrics::DANGER_TINT))
            })
            .when(self.disabled, |button| {
                button.opacity(metrics::DISABLED_OPACITY)
            })
            .when(!self.disabled, Styled::cursor_pointer)
            .when(!self.disabled && filled && !self.secondary, |button| {
                button.hover(move |style| style.bg(hover))
            })
            .when(!self.disabled && self.hover_ground, |button| {
                button.hover(move |style| style.bg(color(theme.active)))
            })
            .child(glyph)
            .when_some(self.tooltip, |button, tooltip| {
                button.tooltip(Tooltip::text(tooltip))
            })
            .when_some(click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            });
        button.style().refine(&self.style);
        button
    }
}
