use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Icon, metrics};

use crate::common::{Ui, related_heading, related_row};
use crate::pages::inputs::accessibility::sections::{
    audio_section, colour_section, density_section, motion_section, text_section,
};
use crate::pages::inputs::accessibility::widgets::nothing;

fn related(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_MD))
        .child(related_heading(ui, tr("settings.related_settings")))
        .child(related_row(
            ui,
            "accessibility-related-appearance",
            (
                Icon::Brush,
                tr("common.appearance").into(),
                tr("settings.messages.change_the_theme_of_your_app").into(),
            ),
            nothing,
        ))
        .into_any_element()
}

pub(crate) fn accessibility_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let column = div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::PAGE_SECTION_GAP))
        .child(text_section(ui))
        .child(density_section(ui))
        .child(colour_section(ui))
        .child(related(ui))
        .child(motion_section(ui))
        .child(audio_section(ui));
    vec![column.into_any_element()]
}
