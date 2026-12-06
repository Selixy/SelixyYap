mod calls;
mod soundboard;

use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Ui, page_section};

pub(super) fn sounds_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        page_section(ui, tr("common.sounds"), calls::voice_sounds(ui)),
        soundboard::soundboard_section(ui),
    ]
}
