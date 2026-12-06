mod camera;
mod stream;

use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Ui, page_section};

pub(super) fn video_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        page_section(ui, tr("settings.camera.camera"), camera::camera_rows(ui)),
        page_section(
            ui,
            tr("settings.streaming.streaming"),
            stream::stream_rows(ui),
        ),
    ]
}
