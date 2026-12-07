use std::collections::HashSet;

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_expressions::{EMOJI_GLYPH, EmojiBoard, EmojiItem, Face, Rect, Scroll};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::face::{emoji_mark, face, previewed};
use crate::conversation::overlay::picker::{
    Picker,
    pictures::Draw,
    tabs::grid::{MARGIN, heading, placed},
};

struct Cell<'a> {
    index: usize,
    at: Rect,
    face: &'a Face,
    usable: bool,
    active: bool,
}

fn cell(shown: Cell<'_>, draw: &mut Draw<'_>, cx: &Context<'_, Picker>) -> AnyElement {
    let Cell {
        index,
        at,
        face: emoji,
        usable,
        active,
    } = shown;
    let theme = theme(cx);
    let ground = color(theme.active);
    let lock = (!usable).then(|| {
        let glyph = Glyph::new(Icon::Lock).size(metrics::ICON_SMALL);
        div().absolute().bottom_0().right_0().child(glyph)
    });
    placed(at)
        .id(("picker-emoji", index))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(metrics::RADIUS_XS))
        .when(active, |cell| cell.bg(ground))
        .when(usable, |cell| cell.cursor_pointer())
        .child(
            div()
                .when(!usable, |face| face.opacity(metrics::DISABLED_OPACITY))
                .child(face(emoji, draw, EMOJI_GLYPH as f32)),
        )
        .children(lock)
        .on_hover(cx.listener(move |picker, over, _, cx| picker.point(index, *over, cx)))
        .on_click(cx.listener(move |picker, _, window, cx| {
            picker.press(index, false, window, cx);
        }))
        .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn emoji_tiles(
    board: &EmojiBoard,
    draw: &mut Draw<'_>,
    scroll: Scroll,
    folded: &HashSet<String>,
    cx: &Context<'_, Picker>,
) -> Vec<AnyElement> {
    let active = previewed(board, draw.hover);
    board
        .grid
        .in_sight(scroll, MARGIN)
        .map(|(index, tile)| match &tile.item {
            EmojiItem::Heading(name) => {
                let section = board.headings.get(&index);
                let section = section.and_then(|section| board.grid.sections.get(*section));
                let mark =
                    section.map(|section| emoji_mark(&section.mark, draw, metrics::ICON_SMALL));
                let folded = folded.contains(name);
                heading(tile.at, mark, name.clone(), folded, cx)
            }
            EmojiItem::Cell { face, usable, .. } => {
                let shown = Cell {
                    index,
                    at: tile.at,
                    face,
                    usable: *usable,
                    active: Some(index) == active,
                };
                cell(shown, draw, cx)
            }
        })
        .collect()
}
