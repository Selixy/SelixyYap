use gpui::EventEmitter;

use super::TextInput;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextInputEvent {
    Changed,
    Submitted,
    Cancelled,
}

impl EventEmitter<TextInputEvent> for TextInput {}
