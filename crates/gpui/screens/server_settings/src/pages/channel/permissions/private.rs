use gpui::{AnyElement, ElementId, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::{
    Glyph, Icon, Switch, metrics, wash_color,
};

use crate::common::{Ui, label, line, note};

struct Card {
    words: &'static str,
    about: &'static str,
    locked: bool,
}

fn card(ui: Ui<'_>, card: Card, switch: Switch) -> AnyElement {
    let head = line()
        .gap(px(metrics::SPACE_XS))
        .child(
            Glyph::new(Icon::Lock)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.text)),
        )
        .child(
            label(ui, card.words)
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(switch);
    let small = |words: &'static str| {
        note(ui, words)
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::SPACE_MD))
            .text_color(ui.ink(|theme| theme.text))
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .p(px(metrics::SPACE_MD))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_MD))
        .border(px(metrics::BORDER))
        .border_color(wash_color(metrics::CARD_BORDER_WASH))
        .bg(wash_color(metrics::CARD_GROUND_WASH))
        .child(head)
        .child(small(card.about))
        .children(
            card.locked
                .then(|| small(tr("common.you_cannot_modify_this_permission_becaus"))),
        )
        .into_any_element()
}

pub(super) fn private_switch(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let category = core.kind == ChannelKind::Category;
    let voice = core.kind == ChannelKind::Voice;
    let access: u64 = if voice {
        (1 << 10) | (1 << 20)
    } else {
        1 << 10
    };
    let private = core.permissions.private(access);
    let rules = ui.app.overwrite_rules(&core.room);
    let locked = (0..64).any(|bit| access & (1u64 << bit) != 0 && rules.locked(bit));
    let (words, about) = if category {
        (
            tr("channel_settings.private_category"),
            tr("channel_settings.by_making_a_category_private_only_select"),
        )
    } else if voice {
        (
            tr("channel_settings.private_channel"),
            tr("channel_settings.by_making_a_channel_private_only_select_2"),
        )
    } else {
        (
            tr("channel_settings.private_channel"),
            tr("channel_settings.by_making_a_channel_private_only_select"),
        )
    };
    let id = ElementId::from("channel-private");
    let switch = Switch::new(id, private);
    let switch = if ready && !locked {
        let send = ui
            .handle
            .send(move || Action::ChannelSettings(ChannelInput::Private(!private)));
        switch.on_toggle(move |_, window, cx| send(&Default::default(), window, cx))
    } else {
        switch.disabled(true)
    };
    let shown = Card {
        words,
        about,
        locked,
    };
    card(ui, shown, switch)
}
