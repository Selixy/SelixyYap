use gpui::{FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::{Theme, Twemoji, color, metrics};

const LEFT: f32 = 81.0;
const WIDTH: f32 = 52.0;

pub fn reaction_inks(theme: &Theme, mine: bool) -> (Hsla, Hsla, Hsla) {
    if mine {
        let mut ink = color(theme.accent);
        ink.l = metrics::REACTION_ME_LIGHTNESS;
        return (color(theme.accent_soft), color(theme.accent), ink);
    }
    let muted = color(theme.muted);
    (
        muted.opacity(metrics::REACTION_FILL_ALPHA),
        muted.opacity(metrics::REACTION_EDGE_ALPHA),
        color(theme.secondary),
    )
}

pub(super) fn reactions(
    emoji: [SharedString; 2],
    counts: [SharedString; 2],
    top: f32,
    theme: &Theme,
) -> impl IntoElement {
    let [first, second] = counts;
    let [mine, other] = emoji;
    div()
        .absolute()
        .left(px(LEFT))
        .top(px(top))
        .flex()
        .gap(px(metrics::REACTION_GAP))
        .child(reaction(mine, first, reaction_inks(theme, true)))
        .child(reaction(other, second, reaction_inks(theme, false)))
}

fn reaction(
    emoji: SharedString,
    count: SharedString,
    inks: (Hsla, Hsla, Hsla),
) -> impl IntoElement {
    let (ground, edge, ink) = inks;
    div()
        .flex()
        .items_center()
        .h(px(metrics::REACTION_HEIGHT))
        .w(px(WIDTH))
        .px(px(metrics::REACTION_PADDING))
        .gap(px(metrics::REACTION_COUNT_GAP))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .border_1()
        .border_color(edge)
        .child(Twemoji::new(emoji, metrics::REACTION_EMOJI))
        .child(
            div()
                .min_w(px(metrics::REACTION_COUNT_WIDTH))
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(count),
        )
}
