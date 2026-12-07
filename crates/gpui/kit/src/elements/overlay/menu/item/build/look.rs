use std::ops::Range;

use super::MenuItem;

impl MenuItem {
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn strong(mut self, part: Range<usize>) -> Self {
        self.strong = vec![part];
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }
}
