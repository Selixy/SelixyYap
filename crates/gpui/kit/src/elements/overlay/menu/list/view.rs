use gpui::{
    AnyElement, App, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, Refineable,
    RenderOnce, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::{
    Menu,
    builder::MenuEntry,
    sub::{Open, parent, watching},
};
use crate::{Dismiss, Separator, color, floating_surface, metrics, theme};

const MENU_LIFT: f32 = 0.01;

impl Styled for Menu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn entry(
    entry: MenuEntry,
    dismiss: Option<&Dismiss>,
    muted: Hsla,
    open: Option<&Open>,
    cx: &App,
) -> AnyElement {
    match entry {
        MenuEntry::Item(mut item) => {
            if !item.keeps_menu() {
                item.dismiss = dismiss.cloned();
            }
            let sub = std::mem::take(&mut item.sub);
            match open {
                Some(open) if !sub.is_empty() => parent(*item, sub, open, dismiss, cx),
                Some(open) => watching(*item, open).into_any_element(),
                None => item.into_any_element(),
            }
        }
        MenuEntry::Separator => Separator::horizontal()
            .my(px(metrics::SPACE_XS))
            .into_any_element(),
        MenuEntry::Group(label) => div()
            .px(px(metrics::SPACE_XS))
            .py(px(metrics::MENU_ITEM_PADDING))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
            .child(label)
            .into_any_element(),
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let muted = color(colors.muted);
        let ground = color(colors.raised).blend(color(colors.text).opacity(MENU_LIFT));
        let room = window.viewport_size().height - px(2. * metrics::FLOATING_WINDOW_MARGIN);
        let dismiss = self.dismiss;
        let nested = self.entries.iter().any(|each| match each {
            MenuEntry::Item(item) => !item.sub.is_empty(),
            _ => false,
        });
        let open = nested.then(|| window.use_keyed_state(self.id.clone(), cx, |_, _| None));
        let entries = self
            .entries
            .into_iter()
            .map(|each| entry(each, dismiss.as_ref(), muted, open.as_ref(), cx))
            .collect::<Vec<_>>();
        let mut menu = floating_surface(cx)
            .id(self.id)
            .bg(ground)
            .occlude()
            .flex()
            .flex_col()
            .min_w(px(metrics::MENU_MIN_WIDTH))
            .max_w(px(metrics::MENU_MAX_WIDTH))
            .max_h(room)
            .when(!nested, |menu| menu.overflow_y_scroll())
            .p(px(metrics::SPACE_XS))
            .children(entries)
            .when_some(dismiss, |menu, dismiss| {
                menu.on_mouse_down_out(move |_, window, cx| dismiss(window, cx))
            });
        menu.style().refine(&self.style);
        menu
    }
}
