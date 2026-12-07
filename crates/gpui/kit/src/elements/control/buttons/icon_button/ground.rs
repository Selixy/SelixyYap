use super::IconButton;

impl IconButton {
    pub fn hover_ground(mut self) -> Self {
        self.hover_ground = true;
        self
    }
}
