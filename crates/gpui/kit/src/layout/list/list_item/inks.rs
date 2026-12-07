use gpui::Hsla;

use super::ListItem;

#[derive(Clone, Copy)]
pub struct ListInks {
    pub idle: Hsla,
    pub hover: Hsla,
    pub lit: Hsla,
}

impl ListItem {
    pub fn inks(mut self, inks: ListInks) -> Self {
        self.inks = Some(inks);
        self
    }
}
