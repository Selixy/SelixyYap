use super::Name;

impl Name {
    pub fn inherit(mut self) -> Self {
        self.inherit = true;
        self
    }

    pub fn line(mut self, height: f32) -> Self {
        self.line = Some(height);
        self
    }
}
