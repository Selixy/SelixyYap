// Le haut-parleur vert d'une personne en salon vocal, avec son infobulle au-dessus au survol.

use std::sync::Arc;

use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, above_tip, metrics, speaker_color};

pub(crate) fn voice_icon(private: bool) -> Icon {
    if private {
        Icon::Volume2Lock
    } else {
        Icon::Volume2
    }
}

fn tip((name, private): &(Arc<str>, bool), cx: &App) -> AnyElement {
    let words = format!("{} ({})", tr("active_now.in_a_voice_channel"), name);
    let row = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(
            Glyph::new(voice_icon(*private))
                .size(metrics::TIME_TEXT_SIZE)
                .color(speaker_color(cx)),
        )
        .child(words);
    above_tip(row.into_any_element(), cx).into_any_element()
}

pub(super) fn voice_mark(
    id: SharedString,
    place: &(Arc<str>, bool),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let over = window.use_keyed_state(id.clone(), cx, |_, _| false);
    let shown = *over.read(cx);
    let glyph = Glyph::new(voice_icon(place.1))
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
        .children(shown.then(|| tip(place, cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Icon, voice_icon};

    #[test]
    fn a_private_voice_channel_wears_the_lock() {
        assert!(voice_icon(true) == Icon::Volume2Lock);
        assert!(voice_icon(false) == Icon::Volume2);
    }
}
