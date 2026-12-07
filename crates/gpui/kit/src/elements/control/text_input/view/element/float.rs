use gpui::{
    AnyView, App, AvailableSpace, Context, Corner, IntoElement, ParentElement, Pixels, Point,
    Window, anchored, point, px,
};

use crate::{TextInput, elements::control::text_input::view::layout::TextLayout};

impl TextInput {
    pub fn set_floating(&mut self, floating: Option<(usize, AnyView)>, cx: &mut Context<'_, Self>) {
        self.floating = floating;
        cx.notify();
    }
}

pub(super) fn place(
    input: &TextInput,
    layout: &TextLayout,
    origin: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some((index, view)) = input.floating.clone() else {
        return;
    };
    let at = origin + layout.point_for_index(index);
    let mut floating = anchored()
        .anchor(Corner::BottomLeft)
        .position(at)
        .snap_to_window()
        .child(view)
        .into_any_element();
    floating.layout_as_root(AvailableSpace::min_size(), window, cx);
    window.defer_draw(floating, point(px(0.), px(0.)), 1);
}
