use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonKind, metrics};

use crate::common::{Ui, button, page_section, stack};
use crate::pages::inputs::accessibility::widgets::{
    Anchor, Mark, field_row, nothing, scale, switch_row,
};

pub(crate) fn audio_section(ui: Ui<'_>) -> AnyElement {
    let speeds = vec![
        Mark::at(tr("settings.messages.slower"), 0.0).anchor(Anchor::Start),
        Mark::at("x1.0", 0.1).current(),
        Mark::at(tr("settings.messages.faster"), 1.0).anchor(Anchor::End),
    ];
    let speed = stack()
        .gap(px(metrics::SPACE_LG))
        .child(scale(ui, speeds, 0.1))
        .child(button("accessibility-speech-preview", tr("common.preview"), ButtonKind::Primary, Some(nothing)))
        .into_any_element();
    let rows = vec![
        field_row(
            ui,
            tr("settings.messages.text_to_speech_speed"),
            tr("settings.messages.controls_how_fast_text_is_read_aloud_whe"),
            speed,
        ),
        switch_row(
            ui,
            "accessibility-image-descriptions",
            tr("settings.messages.show_image_descriptions"),
            Some(tr("settings.messages.image_descriptions_are_used_by_screen_re").into()),
            false,
        ),
        switch_row(
            ui,
            "accessibility-legacy-input",
            tr("settings.messages.use_the_legacy_message_input"),
            Some(tr("settings.messages.turns_off_most_chat_features_but_may_wor").into()),
            false,
        ),
    ];
    page_section(ui, tr("settings.messages.audio_and_screen_reader"), rows)
}
