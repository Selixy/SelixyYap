use gpui::{Context, Pixels, Point, Window, point};

use crate::{FormatBar, TextInput, TextMark};

pub(super) fn top_center(input: &TextInput) -> Point<Pixels> {
    let view = &input.view;
    let first = view.origin + view.layout.point_for_index(input.selected.start);
    let last = view.origin + view.layout.point_for_index(input.selected.end);
    if first.y == last.y {
        return point((first.x + last.x) / 2.0, first.y);
    }
    let right = view.origin.x + view.layout.width();
    point((view.origin.x + right) / 2.0, first.y)
}

pub(super) fn bar(
    input: &TextInput,
    window: &Window,
    cx: &mut Context<'_, TextInput>,
) -> Option<FormatBar> {
    let at = input.format.at.filter(|_| !input.selected.is_empty())?;
    if !input.focus.is_focused(window) {
        return None;
    }
    let this = cx.weak_entity();
    let mut bar = FormatBar::new("format-bar", at);
    for mark in TextMark::ALL {
        if mark == TextMark::Quote {
            bar = bar.divider();
        }
        let target = this.clone();
        bar = bar.tool(mark.icon(), input.is_marked(mark), move |_, cx| {
            target.update(cx, |input, cx| input.format(mark, cx)).ok();
        });
    }
    Some(bar)
}
