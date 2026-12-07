use gpui::{App, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, color, metrics, speaker_color, theme};

use crate::common::status::voice_icon;

pub(super) fn in_voice(private: bool, cx: &App) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(
            Glyph::new(voice_icon(private))
                .size(metrics::ICON_TINY)
                .color(speaker_color(cx)),
        )
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme(cx).muted))
                .child(tr("active_now.in_a_voice_channel")),
        )
}
