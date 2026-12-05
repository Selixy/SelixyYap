use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    RenderImage, SharedString, StatefulInteractiveElement, Styled, StyledImage, div, img, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, MenuItem, color, metrics, theme};

use super::SharePicker;

const CARD_WIDTH: f32 = 154.0;
const CARD_HEIGHT: f32 = 87.0;
const CHOSEN_BORDER: f32 = 2.0;

pub(super) fn row(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    cx: &Context<'_, SharePicker>,
    change: impl Fn(&mut SharePicker) + 'static,
) -> MenuItem {
    let picker = cx.entity();
    MenuItem::new(id.into(), label)
        .checked(checked)
        .on_click(move |_, _, cx| {
            picker.update(cx, |picker, cx| picker.set(&change, cx));
        })
}

pub(super) fn screen_card(
    index: usize,
    title: &str,
    picture: Option<Arc<RenderImage>>,
    chosen: bool,
    cx: &Context<'_, SharePicker>,
) -> AnyElement {
    let colors = theme(cx);
    let edge = color(if chosen { colors.accent } else { colors.line });
    let face = match picture {
        Some(picture) => img(picture)
            .size_full()
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        None => Glyph::new(Icon::ScreenShare)
            .size(metrics::ICON)
            .color(color(colors.faint))
            .into_any_element(),
    };
    let frame = div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(CARD_WIDTH))
        .h(px(CARD_HEIGHT))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_XS))
        .bg(color(colors.sunken))
        .border(px(CHOSEN_BORDER))
        .border_color(edge)
        .child(face);
    let picker = cx.entity();
    div()
        .id(("call-screen", index))
        .flex()
        .flex_col()
        .w(px(CARD_WIDTH))
        .cursor_pointer()
        .child(frame)
        .child(div().truncate().text_center().child(title.to_owned()))
        .on_click(move |_, _, cx: &mut App| {
            picker.update(cx, |picker, cx| {
                picker.set(|picker| picker.pick = index, cx)
            });
        })
        .into_any_element()
}
