mod advanced;
mod input;
mod sounds;
mod video;

use gpui::{AnyElement, App, ClickEvent, Window};
use selixyyap_core::i18n::tr;

use crate::common::{Ui, page_section};

pub(crate) type Inert = fn(&ClickEvent, &mut Window, &mut App);

pub(crate) fn voice_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut sections = vec![page_section(ui, tr("common.voice"), input::input_rows(ui))];
    sections.extend(video::video_sections(ui));
    sections.extend(sounds::sounds_sections(ui));
    sections.push(advanced::advanced_section(ui));
    sections
}
