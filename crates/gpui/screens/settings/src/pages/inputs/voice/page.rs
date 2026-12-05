use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use super::{devices::devices_section, profile::profile_rows, sounds::voice_sounds};
use crate::common::{Ui, page_section};

pub(crate) fn voice_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut rows = devices_section(ui);
    rows.extend(profile_rows(ui));
    vec![
        page_section(ui, tr("common.voice"), rows),
        page_section(ui, tr("common.sounds"), voice_sounds(ui)),
    ]
}
