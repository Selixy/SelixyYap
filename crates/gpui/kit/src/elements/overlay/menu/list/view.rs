use gpui::{
    AnyElement, App, BoxShadow, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Refineable, RenderOnce, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div, point, prelude::FluentBuilder, px,
};

use super::{
    Menu,
    builder::MenuEntry,
    sub::{Open, covers, parent, watching},
};
use selixyyap_theme::backdrop::BORDER_WASH;

use crate::{Dismiss, Separator, color, floating_surface, metrics, theme, wash_color};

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
    fixed: bool,
    cx: &App,
) -> AnyElement {
    match entry {
        MenuEntry::Item(mut item) => {
            item.truncate = fixed;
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
            .w_auto()
            .bg(wash_color(BORDER_WASH))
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
        MenuEntry::Element(element) => element,
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let muted = color(colors.muted);
        let ground = color(colors.raised).blend(color(colors.text).opacity(MENU_LIFT));
        let room = window.viewport_size().height - px(2. * metrics::FLOATING_WINDOW_MARGIN);
        let dismiss = self.dismiss;
        let inner = self.nested;
        let fixed = self.style.size.width.is_some();
        let nested = self.entries.iter().any(|each| match each {
            MenuEntry::Item(item) => !item.sub.is_empty(),
            _ => false,
        });
        let open =
            nested.then(|| window.use_keyed_state(self.id.clone(), cx, |_, _| Default::default()));
        if let Some(above) = &self.above {
            let deeper = open.clone();
            above.update(cx, |sub, _| sub.deeper = deeper);
        }
        let shown = open.clone();
        let entries = self
            .entries
            .into_iter()
            .map(|each| entry(each, dismiss.as_ref(), muted, open.as_ref(), fixed, cx))
            .collect::<Vec<_>>();
        let shadow = BoxShadow {
            color: gpui::black().opacity(metrics::MENU_SHADOW_ALPHA),
            offset: point(px(0.), px(metrics::MENU_SHADOW_DROP)),
            blur_radius: px(metrics::MENU_SHADOW_BLUR),
            spread_radius: px(0.),
        };
        let edge = wash_color(metrics::MENU_BORDER_ALPHA);
        let frame = nested.then(|| {
            div()
                .absolute()
                .inset_0()
                .rounded(px(metrics::RADIUS_SM))
                .border_1()
                .border_color(edge)
        });
        let mut menu = floating_surface(cx)
            .id(self.id)
            .bg(ground)
            .border_color(edge)
            .shadow(vec![shadow])
            .occlude()
            .flex()
            .flex_col()
            .min_w(px(metrics::MENU_MIN_WIDTH))
            .max_w(px(metrics::MENU_MAX_WIDTH))
            .max_h(room)
            .when(!nested, |menu| menu.overflow_y_scroll())
            .p(px(metrics::SPACE_XS))
            .when(nested, |menu| {
                menu.border_0()
                    .p(px(metrics::SPACE_XS + metrics::BORDER))
            })
            .children(frame)
            .children(entries)
            .when_some(dismiss.filter(|_| !inner), |menu, dismiss| {
                menu.on_mouse_down_out(move |event, window, cx| {
                    let on_sub = shown
                        .as_ref()
                        .is_some_and(|open| covers(open, event.position, cx));
                    if on_sub {
                        return;
                    }
                    dismiss(window, cx);
                    if event.button == MouseButton::Left {
                        cx.stop_propagation();
                    }
                })
            });
        menu.style().refine(&self.style);
        menu
    }
}
