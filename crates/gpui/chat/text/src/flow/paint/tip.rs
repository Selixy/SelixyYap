use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Div, Entity, FontWeight, Hitbox, ImageSource, IntoElement,
    ParentElement, Pixels, RenderImage, SharedString, Styled, Window, div, img, px,
};
use selixyyap_core::{emoji::card, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, place_above, pointed_bubble, theme};

use super::Placed;
use crate::{flow::Content, inline::emoji_bounds};

type Named<'a> = (usize, Bounds<Pixels>, &'a Arc<RenderImage>, &'a str);

fn named(placed: &Placed) -> impl Iterator<Item = Named<'_>> {
    placed
        .insets
        .iter()
        .enumerate()
        .filter_map(|(index, inset)| {
            let Content::Picture {
                image: Some(image),
                alt,
                side,
            } = &inset.content
            else {
                return None;
            };
            let opens = placed.spans.iter().any(|span| {
                let link = span.link.as_deref();
                span.range.contains(&inset.range.start)
                    && link.is_some_and(|link| link.starts_with(card::LINK))
            });
            let slot = placed.slots(inset.range.clone()).first().copied()?;
            let shown = emoji_bounds(image, slot.row, *side);
            (opens && alt.starts_with(':')).then_some((index, shown, image, alt.as_str()))
        })
}

fn bubble(image: Arc<RenderImage>, name: SharedString, cx: &App) -> Div {
    let theme = theme(cx);
    let picture = img(ImageSource::Render(image))
        .flex_none()
        .size(px(metrics::EMOJI_JUMBO));
    let words = div()
        .flex()
        .flex_col()
        .child(div().font_weight(FontWeight::MEDIUM).child(name))
        .child(
            div()
                .text_color(color(theme.muted))
                .child(tr("emoji.click_to_learn_more")),
        );
    let row = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .whitespace_nowrap()
        .child(picture)
        .child(words);
    pointed_bubble(row, metrics::EMOJI_TIP_MAX_WIDTH, cx)
}

pub(crate) fn show_tip(
    placed: &Placed,
    shown: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let (_, shown_at, image, name) = named(placed).find(|(index, ..)| Some(*index) == shown)?;
    let tip = bubble(image.clone(), name.to_owned().into(), cx);
    let mut anchor = div()
        .relative()
        .w(shown_at.size.width)
        .h(shown_at.size.height)
        .child(place_above(tip, metrics::EMOJI_TIP_GAP))
        .into_any_element();
    anchor.prepaint_as_root(shown_at.origin, shown_at.size.into(), window, cx);
    Some(anchor)
}

pub(crate) fn follow_tip(
    placed: &Placed,
    hitbox: &Hitbox,
    shown: &Entity<Option<usize>>,
    window: &Window,
    cx: &mut App,
) {
    let pointer = window.mouse_position();
    let under = hitbox
        .is_hovered(window)
        .then(|| named(placed).find(|(_, shown_at, ..)| shown_at.contains(&pointer)))
        .flatten()
        .map(|(index, ..)| index);
    if *shown.read(cx) != under {
        shown.update(cx, |shown, cx| {
            *shown = under;
            cx.notify();
        });
    }
}
