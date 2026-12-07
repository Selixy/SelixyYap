use super::Tab;

impl Tab {
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn ruled(mut self) -> Self {
        self.ruled = true;
        self
    }

    pub fn call(mut self) -> Self {
        self.call = true;
        self
    }
}
