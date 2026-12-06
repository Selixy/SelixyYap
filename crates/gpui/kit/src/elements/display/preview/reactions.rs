use gpui::{FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::metrics;

const LEFT: f32 = 81.0;
const WIDTH: f32 = 52.0;
const EMOJI_GAP: f32 = 6.0;

pub(super) fn reactions(
    counts: [SharedString; 2],
    top: f32,
    dots: (Hsla, Hsla),
    raised: Hsla,
    ink: Hsla,
) -> impl IntoElement {
    let [first, second] = counts;
    div()
        .absolute()
        .left(px(LEFT))
        .top(px(top))
        .flex()
        .gap(px(metrics::REACTION_GAP))
        .child(reaction(first, dots.0, raised, ink))
        .child(reaction(second, dots.1, raised, ink))
}

fn reaction(count: SharedString, dot: Hsla, raised: Hsla, ink: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .h(px(metrics::REACTION_HEIGHT))
        .w(px(WIDTH))
        .px(px(metrics::REACTION_PADDING))
        .gap(px(EMOJI_GAP))
        .rounded(px(metrics::RADIUS_SM))
        .bg(raised)
        .child(div().size(px(metrics::REACTION_EMOJI)).rounded_full().bg(dot))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(count),
        )
}
