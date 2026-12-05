use gpui::{
    AnyElement, App, BoxShadow, Corner, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, black, div, point,
    prelude::FluentBuilder, px, white,
};

use super::{FormatBar, arrow::arrow, builder::Item};
use crate::{Glyph, Popout, color, metrics, plain_theme};

fn shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: white().opacity(metrics::RICH_TOOLTIP_RING_ALPHA),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(metrics::BORDER),
        },
        BoxShadow {
            color: black().opacity(metrics::FORMAT_BAR_SHADOW_OPACITY),
            offset: point(px(0.), px(metrics::FORMAT_BAR_SHADOW_DROP)),
            blur_radius: px(metrics::FORMAT_BAR_SHADOW_BLUR),
            spread_radius: px(0.),
        },
    ]
}

impl FormatBar {
    fn item(&self, index: usize, item: Item, cx: &App) -> AnyElement {
        let theme = plain_theme(cx);
        let Item::Tool {
            icon,
            pressed,
            press,
        } = item
        else {
            return div()
                .flex_none()
                .w(px(metrics::BORDER))
                .h(px(metrics::FORMAT_BAR_DIVIDER_HEIGHT))
                .my(px((metrics::FORMAT_BAR_BUTTON
                    - metrics::FORMAT_BAR_DIVIDER_HEIGHT)
                    / 2.0))
                .mx(px(metrics::FORMAT_BAR_DIVIDER_MARGIN))
                .bg(white().opacity(metrics::FORMAT_BAR_DIVIDER_OPACITY))
                .into_any_element();
        };
        let group = format!("format-bar-{index}");
        let (rest, lit) = (color(theme.secondary), color(theme.text));
        let ink = if pressed { lit } else { rest };
        div()
            .id(SharedString::from(group.clone()))
            .group(group.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(metrics::FORMAT_BAR_BUTTON))
            .cursor_pointer()
            .when(pressed, |button| button.bg(color(theme.active)))
            .hover(|style| style.bg(color(theme.hover)))
            .on_click(move |_, window, cx| press(&(), window, cx))
            .child(
                Glyph::new(icon)
                    .size(metrics::ICON_MEDIUM)
                    .color(ink)
                    .group_hover(group, lit),
            )
            .into_any_element()
    }
}

impl RenderOnce for FormatBar {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let width: f32 = self.items.iter().map(Item::width).sum();
        let ground = color(plain_theme(cx).rail);
        let items = std::mem::take(&mut self.items);
        let row = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| self.item(index, item, cx))
            .collect::<Vec<_>>();
        let bar = div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(metrics::FORMAT_BAR_BUTTON))
            .w(px(width))
            .overflow_hidden()
            .rounded(px(metrics::RADIUS_XS))
            .bg(ground)
            .shadow(shadow())
            .children(row);
        let surface = div()
            .flex()
            .flex_col()
            .items_center()
            .child(bar)
            .child(arrow(ground));
        let at = point(
            self.top_center.x - px(width / 2.0),
            self.top_center.y - px(metrics::FORMAT_BAR_GAP),
        );
        Popout::new(self.id, at)
            .anchor(Corner::BottomLeft)
            .bare()
            .child(surface)
    }
}
