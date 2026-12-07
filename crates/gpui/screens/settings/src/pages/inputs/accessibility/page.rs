use gpui::AnyElement;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::Icon;

use crate::common::{Ui, related_block};
use crate::pages::inputs::accessibility::sections::{
    audio_section, colour_section, density_section, motion_section, text_section,
};
use crate::pages::inputs::accessibility::widgets::nothing;

fn related(ui: Ui<'_>) -> AnyElement {
    related_block(
        ui,
        "accessibility-related-appearance",
        (
            Icon::Brush,
            tr("common.appearance").into(),
            tr("settings.messages.change_the_theme_of_your_app").into(),
        ),
        nothing,
    )
}

pub(crate) fn accessibility_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        text_section(ui),
        density_section(ui),
        colour_section(ui, related(ui)),
        motion_section(ui),
        audio_section(ui),
    ]
}
