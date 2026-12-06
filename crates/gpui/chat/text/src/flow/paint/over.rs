use std::rc::Rc;

use gpui::{
    App, Bounds, CursorStyle, HitboxBehavior, Hsla, IntoElement, SharedString, Styled, TextRun,
    Window, canvas, fill, point, px, size,
};

use super::{Placed, Slot, pill_over};
use crate::{
    flow::{Content, TAIL_SIZE},
    inline::{paint_emoji, paint_place},
};

const UNDERLINE_THICKNESS: f32 = 1.0;
const UNDERLINE_DROP: f32 = 2.0;

fn decorate(placed: &Placed, hovered: Option<usize>, window: &mut Window) {
    for (index, span) in placed.spans.iter().enumerate() {
        let cover = span.pill.filter(|pill| pill.cover);
        let underline = span.underline.filter(|_| hovered == Some(index));
        if cover.is_none() && underline.is_none() {
            continue;
        }
        for slot in placed.slots(span.range.clone()) {
            if let Some(pill) = cover {
                pill_over(slot.row, pill, window);
            }
            if let Some(ink) = underline {
                let line = Bounds {
                    origin: point(slot.row.origin.x, slot.baseline() + px(UNDERLINE_DROP)),
                    size: size(slot.row.size.width, px(UNDERLINE_THICKNESS)),
                };
                window.paint_quad(fill(line, ink));
            }
        }
    }
}

fn words(text: &SharedString, ink: Hsla, slot: Slot, window: &mut Window, cx: &mut App) {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color: ink,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped = window
        .text_system()
        .shape_line(text.clone(), px(TAIL_SIZE), &[run], None);
    let height = slot.row.size.height;
    let baseline = (height - shaped.ascent - shaped.descent) / 2.0 + shaped.ascent;
    let origin = point(slot.row.origin.x, slot.baseline() - baseline);
    shaped.paint(origin, height, window, cx).ok();
}

fn fill_insets(placed: &Placed, window: &mut Window, cx: &mut App) {
    for inset in &placed.insets {
        let Some(slot) = placed.slots(inset.range.clone()).first().copied() else {
            continue;
        };
        match &inset.content {
            Content::Picture {
                image: Some(image),
                side,
                ..
            } => paint_emoji(image, slot.row, *side, window),
            Content::Picture { image: None, .. } => {}
            Content::Words { text, ink } => words(text, *ink, slot, window, cx),
            Content::Place { icon, size, ink } => {
                let anchor = (slot.row.origin.x, slot.content().center().y, slot.baseline());
                paint_place(*icon, *size, *ink, anchor, window, cx);
            }
        }
    }
}

pub(crate) fn over(placed: Rc<Placed>) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            if let Some(bind) = &placed.bind {
                bind.enroll(&placed, bounds);
                window.set_cursor_style(CursorStyle::IBeam, &hitbox);
            }
            let hovered = placed.hovered(&hitbox, window);
            fill_insets(&placed, window, cx);
            decorate(&placed, hovered, window);
            if placed.spans.iter().any(|span| span.link.is_some()) {
                placed.watch(hitbox, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
