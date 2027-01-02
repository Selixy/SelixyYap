use gpui::{
    AnyElement, App, Div, Hsla, IntoElement, ParentElement, Styled, div, img, px, relative,
};
use selixyyap_core::network::Network;
use selixyyap_gpui_kit::{color, theme};
use selixyyap_look::{dot_frame, dot_metrics};

use super::frame::place;

const STAND_IN_RATIO: f32 = 0.7;

fn stand_in(network: Network, side: f32, cx: &App) -> AnyElement {
    let colors = theme(cx);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(color(colors.avatar))
        .text_color(color(colors.text))
        .text_size(px(side * STAND_IN_RATIO))
        .line_height(relative(1.0))
        .children(network.label().get(..1))
        .into_any_element()
}

pub(crate) fn logo_mark(network: Network, avatar: f32, ground: Hsla, cx: &App) -> Div {
    let (side, stroke, _) = dot_metrics(avatar as u32);
    let (side, stroke) = (side as f32, stroke as f32);
    let picture = match network.messenger().and_then(|known| known.logo.as_deref()) {
        Some(path) => img(path.to_path_buf()).size_full().into_any_element(),
        None => stand_in(network, side, cx),
    };
    place(dot_frame(avatar, None))
        .rounded_full()
        .bg(ground)
        .child(
            div()
                .absolute()
                .left(px(stroke))
                .top(px(stroke))
                .size(px(side))
                .child(picture),
        )
}
