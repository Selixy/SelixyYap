// A code block's box, and the copy button shown over it under the pointer
// (`.codeContainer_ku1OHH:hover .codeActions_ku1OHH` of the web client).
use gpui::{
    ClipboardItem, Div, ElementId, Hsla, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px, relative,
};
use selixyyap_gpui_kit::{Glyph, Icon, color};

use crate::inline::Pen;

const RADIUS: f32 = 4.0;
const PADDING_SCALE: f32 = 0.5;
const MAX_WIDTH: f32 = 0.9;
const ACTIONS_TOP: f32 = 8.0;
const ACTIONS_END: f32 = 4.0;
const ACTIONS_ICON: f32 = 16.0;

fn copy(group: SharedString, source: String, ink: Hsla) -> Stateful<Div> {
    div()
        .id(ElementId::from(group.clone()))
        .absolute()
        .top(px(ACTIONS_TOP))
        .right(px(ACTIONS_END))
        .cursor_pointer()
        .invisible()
        .group_hover(group, |actions| actions.visible())
        .child(Glyph::new(Icon::Copy).size(ACTIONS_ICON).color(ink))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(ClipboardItem::new_string(source.clone()));
        })
}

pub(super) fn boxed(text: Div, pen: &Pen, (id, source): (&ElementId, String)) -> Div {
    let group = SharedString::from(format!("code-{id}"));
    div()
        .group(group.clone())
        .relative()
        .w_full()
        .max_w(relative(MAX_WIDTH))
        .p(px(pen.size * PADDING_SCALE))
        .bg(color(pen.theme.panel))
        .border_1()
        .border_color(color(pen.theme.line))
        .rounded(px(RADIUS))
        .child(text)
        .child(copy(group, source, color(pen.theme.text)))
}
