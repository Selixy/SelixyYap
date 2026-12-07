use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{ServerSettings, StickersPage},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{
    card::card_view,
    rail::{Knob, rail},
};
use crate::{
    common::{Ui, intro, page as column, rule, stack, title},
    pages::server::expressions::sticker::{banner, no_boost},
};

fn step(rail: AnyElement, part: AnyElement) -> AnyElement {
    div()
        .flex()
        .w_full()
        .gap(px(metrics::STICKER_RAIL_GAP))
        .child(rail)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pb(px(metrics::SPACE_MD))
                .child(part),
        )
        .into_any_element()
}

fn top(ui: Ui<'_>, unboosted: bool) -> (Div, Option<Div>) {
    let about = (!unboosted).then(|| {
        intro(
            ui,
            tr("server_settings.expressions.stickers_can_be_static_jpg_png_or_animat"),
        )
        .into_any_element()
    });
    let head = stack()
        .gap(px(metrics::SPACE_MD))
        .child(title(ui, tr("common.stickers")))
        .children(about)
        .children(unboosted.then(|| banner(ui)));
    let divide = unboosted.then(|| {
        div()
            .w_full()
            .py(px(metrics::SPACE_LG - metrics::SPACE_XXS))
            .child(rule())
    });
    (head, divide)
}

pub(crate) fn sticker_page(ui: Ui<'_>, core: &ServerSettings, page: &StickersPage) -> AnyElement {
    let rules = ui.app.expression_rules(&core.server);
    let may_upload = (rules.manage || rules.create) && !page.full();
    let cards = page.cards();
    let last = cards.len().saturating_sub(1);
    let unboosted = page.level() == 0;
    let start = unboosted.then(|| step(rail(ui, Knob::Start, true, false), no_boost(ui)));
    let steps = cards.iter().enumerate().map(|(index, card)| {
        let knob = if card.unlocked {
            Knob::Reached
        } else {
            Knob::Locked
        };
        let lit = cards.get(index + 1).is_some_and(|next| next.unlocked);
        step(
            rail(ui, knob, lit, index == last),
            card_view(ui, card, &rules, may_upload),
        )
    });
    let (head, divide) = top(ui, unboosted);
    column()
        .child(head)
        .children(divide)
        .child(stack().gap_0().children(start).children(steps))
        .into_any_element()
}
