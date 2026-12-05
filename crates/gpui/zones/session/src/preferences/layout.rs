use selixyyap_layout::Layout;

use crate::session::Session;

impl Session {
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn layout_mut(&mut self) -> &mut Layout {
        &mut self.layout
    }

    pub fn pinned(&self) -> &[String] {
        &self.layout.pinned
    }

    pub fn slash_suggestions(&self) -> bool {
        self.layout.prefs.slash_suggestions.unwrap_or(true)
    }

    pub fn send_button(&self) -> bool {
        self.layout.prefs.send_button.unwrap_or(false)
    }
}
