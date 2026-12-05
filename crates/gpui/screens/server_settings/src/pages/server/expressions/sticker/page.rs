use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{ExpressionRules, LEVEL_BOOSTS, ServerSettings, StickerCard, StickersPage},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use super::{
    banner::{banner, no_boost},
    tile::{add_tile, sticker_tile},
};
use crate::common::{Ui, intro, line, note, page as column, stack, title};

const GAP: f32 = 12.0;
const LEVEL_SPAN: usize = 1000;
const RAIL_WIDTH: f32 = 2.0;
const DOT: f32 = 24.0;
const RAIL_INSET: f32 = 38.0;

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

fn head(ui: Ui<'_>, card: &StickerCard<'_>) -> AnyElement {
    let name = match card.level {
        0 => tr("server_settings.expressions.free_slots").to_owned(),
        level => fill(tr("common.level"), &[&level]),
    };
    let lock = (!card.unlocked).then(|| {
        Glyph::new(Icon::Lock)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.secondary))
    });
    line()
        .children(lock)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(metrics::TEXT_SIZE))
                        .line_height(px(metrics::LINE_HEIGHT))
                        .font_weight(FontWeight::BOLD)
                        .text_color(ui.ink(|theme| theme.text))
                        .child(name),
                )
                .child(note(ui, status(card))),
        )
        .into_any_element()
}

fn dot(ui: Ui<'_>, card: &StickerCard<'_>, last: bool) -> AnyElement {
    let colour = ui.ink(|theme| theme.accent);
    let mark = card.unlocked.then(|| {
        Glyph::new(Icon::Check)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.on_accent))
    });
    let knob = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(DOT))
        .rounded(px(DOT))
        .bg(if card.unlocked { colour } else { ui.ink(|theme| theme.muted) })
        .children(mark);
    let rail = div()
        .flex_1()
        .w(px(RAIL_WIDTH))
        .bg(colour)
        .into_any_element();
    div()
        .flex()
        .flex_col()
        .items_center()
        .w(px(RAIL_INSET))
        .flex_none()
        .child(knob)
        .children((!last).then_some(rail))
        .into_any_element()
}

fn card_view(
    ui: Ui<'_>,
    card: &StickerCard<'_>,
    rules: &ExpressionRules<'_>,
    may_upload: bool,
) -> AnyElement {
    let adds = card.next && may_upload;
    let tiles = card
        .stickers
        .iter()
        .enumerate()
        .map(|(index, listed)| sticker_tile(ui, listed, rules, card.level * LEVEL_SPAN + index))
        .chain(adds.then(|| add_tile(ui)));
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_SM))
        .w_full()
        .p(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.line))
        .bg(ui.ink(|theme| theme.raised))
        .child(head(ui, card));
    if !card.stickers.is_empty() || adds {
        body = body.child(div().flex().flex_wrap().gap(px(GAP)).children(tiles));
    }
    body.into_any_element()
}

fn step(ui: Ui<'_>, card: &StickerCard<'_>, last: bool, rules: &ExpressionRules<'_>, may_upload: bool) -> AnyElement {
    div()
        .flex()
        .w_full()
        .gap(px(metrics::SPACE_SM))
        .child(dot(ui, card, last))
        .child(div().flex_1().min_w_0().child(card_view(ui, card, rules, may_upload)))
        .into_any_element()
}

pub(crate) fn sticker_page(ui: Ui<'_>, core: &ServerSettings, page: &StickersPage) -> AnyElement {
    let rules = ui.app.expression_rules(&core.server);
    let may_upload = (rules.manage || rules.create) && !page.full();
    let cards = page.cards();
    let last = cards.len().saturating_sub(1);
    let frise = cards
        .iter()
        .enumerate()
        .map(|(index, card)| step(ui, card, index == last, &rules, may_upload));
    let unboosted = page.level() == 0;
    column()
        .child(title(ui, tr("common.stickers")))
        .child(intro(
            ui,
            tr("server_settings.expressions.stickers_can_be_static_jpg_png_or_animat"),
        ))
        .children(unboosted.then(|| banner(ui)))
        .children(unboosted.then(|| no_boost(ui)))
        .child(stack().gap(px(metrics::SPACE_MD)).children(frise))
        .into_any_element()
}
