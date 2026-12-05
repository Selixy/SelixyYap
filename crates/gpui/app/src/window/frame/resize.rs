use gpui::{
    AnyElement, CursorStyle, Decorations, Div, InteractiveElement, IntoElement, MouseButton,
    ResizeEdge, Styled, Window, div, px,
};

const EDGE: f32 = 5.0;
const CORNER: f32 = 8.0;

fn grip(edge: ResizeEdge) -> Div {
    let strip = div().absolute();
    let corner = || div().absolute().size(px(CORNER));
    match edge {
        ResizeEdge::Top => strip.top_0().left(px(CORNER)).right(px(CORNER)).h(px(EDGE)),
        ResizeEdge::Bottom => strip
            .bottom_0()
            .left(px(CORNER))
            .right(px(CORNER))
            .h(px(EDGE)),
        ResizeEdge::Left => strip
            .left_0()
            .top(px(CORNER))
            .bottom(px(CORNER))
            .w(px(EDGE)),
        ResizeEdge::Right => strip
            .right_0()
            .top(px(CORNER))
            .bottom(px(CORNER))
            .w(px(EDGE)),
        ResizeEdge::TopLeft => corner().top_0().left_0(),
        ResizeEdge::TopRight => corner().top_0().right_0(),
        ResizeEdge::BottomLeft => corner().bottom_0().left_0(),
        ResizeEdge::BottomRight => corner().bottom_0().right_0(),
    }
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

pub fn resize_edges(window: &Window) -> Vec<AnyElement> {
    let Decorations::Client { tiling } = window.window_decorations() else {
        return Vec::new();
    };
    if window.is_maximized() || window.is_fullscreen() {
        return Vec::new();
    }
    [
        (ResizeEdge::Top, !tiling.top),
        (ResizeEdge::Bottom, !tiling.bottom),
        (ResizeEdge::Left, !tiling.left),
        (ResizeEdge::Right, !tiling.right),
        (ResizeEdge::TopLeft, !tiling.top && !tiling.left),
        (ResizeEdge::TopRight, !tiling.top && !tiling.right),
        (ResizeEdge::BottomLeft, !tiling.bottom && !tiling.left),
        (ResizeEdge::BottomRight, !tiling.bottom && !tiling.right),
    ]
    .into_iter()
    .filter(|(_, free)| *free)
    .map(|(edge, _)| {
        grip(edge)
            .occlude()
            .cursor(cursor(edge))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.start_window_resize(edge);
            })
            .into_any_element()
    })
    .collect()
}
