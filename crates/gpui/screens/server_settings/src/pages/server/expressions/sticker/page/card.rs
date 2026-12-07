use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ExpressionRules, LEVEL_BOOSTS, StickerCard, StickerInput},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, metrics, wash_color};

use crate::{
    common::{Ui, button, line, note},
    pages::server::expressions::sticker::sticker_tile,
};

const LEVEL_SPAN: usize = 1000;

fn status(card: &StickerCard<'_>) -> String {
    if !card.unlocked {
        return fill(
            tr("server_settings.expressions.boosts"),
            &[&LEVEL_BOOSTS[card.level]],
        );
    }
    let free = card.slots.saturating_sub(card.stickers.len());
    let words = if card.slots == 1 {
        tr("server_settings.expressions.slot_free")
    } else {
        tr("server_settings.expressions.slots_free")
    };
    fill(words, &[&free, &card.slots])
}

fn upload_button(ui: Ui<'_>) -> Button {
    button(
        "sticker-add",
        tr("common.upload_sticker"),
        ButtonKind::Primary,
        Some(ui.handle.send(|| Action::Stickers(StickerInput::Upload))),
    )
    .size(ButtonSize::Sm)
}

fn head(ui: Ui<'_>, card: &StickerCard<'_>, adds: bool) -> AnyElement {
    let name = match card.level {
        0 => tr("server_settings.expressions.free_slots").to_owned(),
        level => fill(tr("common.level"), &[&level]),
    };
    let lock = (!card.unlocked).then(|| {
        Glyph::new(Icon::Lock)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.secondary))
    });
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ui.ink(|theme| theme.text))
                .child(name),
        )
        .child(
            note(ui, status(card))
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::SPACE_MD))
                .text_color(ui.ink(|theme| theme.text)),
        );
    let upload = adds.then(|| upload_button(ui));
    line()
        .p(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .bg(if card.unlocked {
            ui.ink(|theme| theme.raised)
        } else {
            wash_color(metrics::CARD_HEAD_WASH)
        })
        .children(lock)
        .child(words)
        .children(upload)
        .into_any_element()
}

fn slot() -> AnyElement {
    div()
        .flex_none()
        .w(px(metrics::STICKER_SLOT_WIDTH))
        .h(px(metrics::STICKER_SLOT_HEIGHT))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_dashed()
        .border_color(wash_color(metrics::CARD_BORDER_WASH))
        .bg(wash_color(metrics::CARD_GROUND_WASH))
        .into_any_element()
}

pub(super) fn card_view(
    ui: Ui<'_>,
    card: &StickerCard<'_>,
    rules: &ExpressionRules<'_>,
    may_upload: bool,
) -> AnyElement {
    let free = if card.unlocked {
        card.slots.saturating_sub(card.stickers.len())
    } else {
        0
    };
    let tiles = card
        .stickers
        .iter()
        .enumerate()
        .map(|(index, listed)| sticker_tile(ui, listed, rules, card.level * LEVEL_SPAN + index))
        .chain(std::iter::repeat_with(slot).take(free));
    let grid = (free > 0 || !card.stickers.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::STICKER_SLOT_GAP))
            .p(px(metrics::SPACE_MD))
            .children(tiles)
    });
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(metrics::STICKER_CARD_WIDTH))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(wash_color(metrics::CARD_BORDER_WASH))
        .bg(wash_color(metrics::CARD_GROUND_WASH))
        .child(head(ui, card, card.next && may_upload))
        .children(grid)
        .into_any_element()
}
