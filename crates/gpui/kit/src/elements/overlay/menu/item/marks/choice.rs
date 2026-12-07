use super::super::MenuItem;

impl MenuItem {
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub fn radio(mut self, selected: bool) -> Self {
        self.radio = Some(selected);
        self
    }

    pub fn ruled(mut self) -> Self {
        self.ruled = true;
        self
    }

    pub fn children(mut self, items: Vec<MenuItem>) -> Self {
        self.submenu = true;
        self.sub = items;
        self
    }
}
