use gpui::AnyElement;

use super::{custom::custom_sections, defaults::default_section};
use crate::common::Ui;

pub(crate) fn keybinds_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut sections = custom_sections(ui);
    sections.push(default_section(ui));
    sections
}
