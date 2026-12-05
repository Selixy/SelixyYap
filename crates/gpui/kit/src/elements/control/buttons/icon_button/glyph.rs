use super::IconButton;

impl IconButton {
    pub fn glyph_size(mut self, size: f32) -> Self {
        self.glyph = Some(size);
        self
    }
}
