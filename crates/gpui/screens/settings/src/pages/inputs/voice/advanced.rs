use gpui::{AnyElement, IntoElement};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonKind, ButtonSize, Icon, IconButton};

use super::Inert;
use crate::common::{Ui, button, note, page_section, setting_row};

pub(super) fn advanced_section(ui: Ui<'_>) -> AnyElement {
    let diagnostics = setting_row(
        ui,
        tr("settings.advanced.show_diagnostic_settings"),
        vec![note(ui, tr("settings.advanced.diagnostic_settings_about")).into_any_element()],
        Some(
            IconButton::new("diagnostics-fold", Icon::ChevronDown)
                .size(ButtonSize::Lg)
                .disabled(true)
                .into_any_element(),
        ),
    );
    let reset = setting_row(
        ui,
        tr("settings.advanced.reset_all_voice_video"),
        vec![note(ui, tr("settings.advanced.reset_voice_video_about")).into_any_element()],
        Some(
            button(
                "voice-reset",
                tr("settings.editor.reset"),
                ButtonKind::SecondaryDanger,
                None::<Inert>,
            )
            .into_any_element(),
        ),
    );
    page_section(
        ui,
        tr("settings.advanced.advanced"),
        vec![diagnostics, reset],
    )
}
