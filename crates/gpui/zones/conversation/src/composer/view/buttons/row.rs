use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::{
    corner::corner,
    extras::{apps, gift},
    send::send,
};
use crate::{composer::Composer, conversation::PickerTab};

const BUTTON_TOP: f32 = 12.0;

fn button(tab: PickerTab, cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let (id, icon, tip) = match tab {
        PickerTab::Gifs => ("composer-gifs", Icon::Gif, "composer.open_gif_picker"),
        PickerTab::Stickers => (
            "composer-stickers",
            Icon::Sticker,
            "composer.open_sticker_picker",
        ),
        PickerTab::Emoji => ("composer-emoji", Icon::Smile, "common.add_an_emoji"),
    };
    let open = cx.listener(move |composer, event: &gpui::MouseDownEvent, _, cx| {
        composer.pick(tab, Some(event.position), cx);
    });
    let face = IconButton::new(id, icon)
        .size(ButtonSize::Sm)
        .plain()
        .hover_ground()
        .tooltip(tr(tip));
    let face = match tab {
        PickerTab::Emoji => face.glyph_size(metrics::COMPOSER_EMOJI),
        PickerTab::Gifs | PickerTab::Stickers => face,
    };
    div().on_mouse_down(MouseButton::Left, open).child(face)
}

pub(in crate::composer::view) fn buttons(
    composer: &Composer,
    cx: &Context<'_, Composer>,
) -> impl IntoElement + use<> {
    let facts = &composer.facts;
    let shown = [
        facts.gifs.then_some(PickerTab::Gifs),
        facts.stickers.then_some(PickerTab::Stickers),
        Some(PickerTab::Emoji),
    ];
    div()
        .relative()
        .flex()
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .pt(px(BUTTON_TOP))
        .child(corner(composer))
        .when(facts.gift, |row| row.child(gift(cx)))
        .children(shown.into_iter().flatten().map(|tab| button(tab, cx)))
        .when(facts.apps, |row| row.child(apps(cx)))
        .when(
            !composer.inline && composer.session.read(cx).send_button(),
            |row| row.child(send(composer, cx)),
        )
}
