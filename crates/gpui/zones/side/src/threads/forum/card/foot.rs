use gpui::{App, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_chat::Pictures;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_side::Card;

use super::parts::emoji;

const CHIP: f32 = 22.0;
const CHIP_EMOJI: f32 = 14.0;

pub(super) fn foot(card: &Card, pictures: &Pictures, cx: &App) -> Div {
    let theme = theme(cx);
    let reaction = card.reaction.as_ref().map(|(shown, count)| {
        let count = (!count.is_empty()).then(|| {
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.secondary))
                .child(count.clone())
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .h(px(CHIP))
            .px(px(metrics::SPACE_XXS))
            .rounded(px(metrics::RADIUS_XS))
            .border_1()
            .border_color(color(theme.line))
            .bg(color(theme.raised))
            .child(emoji(shown, CHIP_EMOJI, pictures))
            .children(count)
    });
    let replies = Glyph::new(Icon::MessageCircle)
        .size(CHIP_EMOJI)
        .color(color(theme.muted));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(CHIP))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme.muted))
        .children(reaction)
        .child(replies)
        .child(card.replies.to_string())
        .child("•")
        .child(div().min_w_0().truncate().child(card.time.clone()))
}
