use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Toggle, Ui};

pub(crate) fn tuning_row(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let level_voice = session
        .read(ui.cx)
        .layout()
        .voice
        .level_voice
        .unwrap_or(true);
    Toggle::new(tr("settings.profile.automatic_gain_control"), level_voice)
        .about(tr(
            "settings.profile.automatically_adjust_microphone_volume_t",
        ))
        .row(
            ui,
            "toggle-agc",
            Some(ui.handle.modify(move |layout, root, _| {
                let cur = layout.voice.level_voice.unwrap_or(true);
                layout.voice.level_voice = Some(!cur);
                selixyyap_core::leveling::set_enabled(!cur);
                selixyyap_layout::store(root, "level_voice", !cur);
            })),
        )
}
