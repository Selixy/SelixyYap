use std::rc::Rc;

use gpui::{
    App, Bounds, CursorStyle, ElementId, Hitbox, HitboxBehavior, Hsla, IntoElement, SharedString,
    Styled, TextRun, Window, canvas, fill, point, px, size,
};
use selixyyap_gpui_kit::{paint_inline, spoiler_color};

use super::{Placed, Slot, follow_tip, pill_over, show_tip};
use crate::{
    flow::{Content, TAIL_SIZE},
    inline::{Pill, emoji_bounds, paint_place},
};

const UNDERLINE_THICKNESS: f32 = 1.0;
const UNDERLINE_DROP: f32 = 2.0;

fn decorate(placed: &Placed, hovered: Option<usize>, window: &mut Window, cx: &App) {
    for (index, span) in placed.spans.iter().enumerate() {
        let cover = span.pill.filter(|pill| pill.cover).map(|pill| Pill {
            color: spoiler_color(hovered == Some(index), cx),
            ..pill
        });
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

fn fill_insets(placed: &Placed, hitbox: &Hitbox, window: &mut Window, cx: &mut App) {
    for (index, inset) in placed.insets.iter().enumerate() {
        let Some(slot) = placed.slots(inset.range.clone()).first().copied() else {
            continue;
        };
        match &inset.content {
            Content::Picture {
                image: Some(image),
                side,
                ..
            } => paint_inline(
                ElementId::from(("emoji", index)),
                image.clone(),
                (emoji_bounds(image, slot.row, *side), hitbox.clone()),
                (window, cx),
            ),
            Content::Picture { image: None, .. } => {}
            Content::Words { text, ink } => words(text, *ink, slot, window, cx),
            Content::Place { icon, size, ink } => {
                let anchor = (
                    slot.row.origin.x,
                    slot.content().center().y,
                    slot.baseline(),
                );
                paint_place(*icon, *size, *ink, anchor, window, cx);
            }
        }
    }
}

pub(crate) fn over(placed: Rc<Placed>) -> impl IntoElement {
    let seen = placed.clone();
    canvas(
        move |bounds, window, cx| {
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            let shown = window.use_keyed_state("emoji-tip", cx, |_, _| None);
            let tip = show_tip(&seen, *shown.read(cx), window, cx);
            (hitbox, shown, tip)
        },
        move |bounds, (hitbox, shown, tip), window, cx| {
            if let Some(bind) = &placed.bind {
                bind.enroll(&placed, bounds);
                window.set_cursor_style(CursorStyle::IBeam, &hitbox);
            }
            let hovered = placed.hovered(&hitbox, window);
            fill_insets(&placed, &hitbox, window, cx);
            decorate(&placed, hovered, window, cx);
            follow_tip(&placed, &hitbox, &shown, window, cx);
            if let Some(mut tip) = tip {
                tip.paint(window, cx);
            }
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
