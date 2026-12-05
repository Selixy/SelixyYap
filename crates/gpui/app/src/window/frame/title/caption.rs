use gpui::{
    App, Decorations, Div, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Colour, Glyph, Icon, color, theme};

use super::TITLE_BAR_HEIGHT;
use crate::system::closing;

const GLYPH: f32 = 10.0;

fn caption(
    id: &'static str,
    icon: Icon,
    lit: Colour,
    ground: Colour,
    act: fn(&mut Window, &mut App),
    cx: &App,
) -> impl IntoElement + use<> {
    let (rest, lit, ground) = (color(theme(cx).secondary), color(lit), color(ground));
    div()
        .id(id)
        .group(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(TITLE_BAR_HEIGHT))
        .hover(move |style| style.bg(ground))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| act(window, cx))
        .child(
            Glyph::new(icon)
                .size(GLYPH)
                .color(rest)
                .group_hover(id, lit),
        )
}

fn close_window(window: &mut Window, cx: &mut App) {
    closing(cx);
    window.remove_window();
}

pub(super) fn captions(window: &Window, cx: &App) -> Option<Div> {
    if matches!(window.window_decorations(), Decorations::Server) {
        return None;
    }
    let colors = theme(cx);
    let (text, hover) = (colors.text, colors.hover);
    let size = if window.is_maximized() {
        Icon::CaptionRestore
    } else {
        Icon::CaptionMax
    };
    let offered = window.window_controls();
    let minimize = offered.minimize.then(|| {
        let act = |window: &mut Window, _: &mut App| window.minimize_window();
        caption("caption-min", Icon::CaptionMin, text, hover, act, cx)
    });
    let maximize = offered.maximize.then(|| {
        let act = |window: &mut Window, _: &mut App| window.zoom_window();
        caption("caption-max", size, text, hover, act, cx)
    });
    let close = caption(
        "caption-close",
        Icon::CaptionClose,
        colors.on_danger,
        colors.danger,
        close_window,
        cx,
    );
    Some(
        div()
            .flex()
            .flex_none()
            .children(minimize)
            .children(maximize)
            .child(close),
    )
}
