use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use super::super::Inert;
use crate::common::{Toggle, Ui};

pub(super) fn stream_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        Toggle::new(tr("settings.streaming.show_stream_previews"), false)
            .about(tr(
                "settings.streaming.allows_others_to_see_a_preview_of_your_s",
            ))
            .row(ui, "toggle-stream-preview", None::<Inert>),
    ]
}
