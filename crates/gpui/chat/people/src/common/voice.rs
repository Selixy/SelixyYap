// Le haut-parleur vert d'une personne en salon vocal, avec son infobulle au-dessus au survol.

use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, above_tip, metrics, speaker_color};

fn tip(channel: &str, cx: &App) -> AnyElement {
    let words = format!("{} ({channel})", tr("active_now.in_a_voice_channel"));
    let row = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(
            Glyph::new(Icon::Volume2)
                .size(metrics::TIME_TEXT_SIZE)
                .color(speaker_color(cx)),
        )
        .child(words);
    above_tip(row.into_any_element(), cx).into_any_element()
}

pub(super) fn voice_mark(
    id: SharedString,
    channel: &str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let over = window.use_keyed_state(id.clone(), cx, |_, _| false);
    let shown = *over.read(cx);
    let glyph = Glyph::new(Icon::Volume2)
        .size(metrics::TIME_TEXT_SIZE)
        .color(speaker_color(cx));
    div()
        .id(id)
        .relative()
        .flex_none()
        .on_hover(move |hovered, _, cx| {
            over.update(cx, |state, cx| {
                if *state != *hovered {
                    *state = *hovered;
                    cx.notify();
                }
            });
        })
        .child(glyph)
        .children(shown.then(|| tip(channel, cx)))
        .into_any_element()
}
