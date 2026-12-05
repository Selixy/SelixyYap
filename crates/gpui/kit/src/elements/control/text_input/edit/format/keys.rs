use gpui::{Action, KeyBinding};

use super::mark::TextMark;
use crate::TEXT_INPUT_CONTEXT;

#[derive(Clone, Copy, Debug, PartialEq, Action)]
#[action(namespace = text_input, no_json)]
pub struct FormatText {
    pub mark: TextMark,
}

pub(crate) fn format_bindings() -> [KeyBinding; 4] {
    let context = Some(TEXT_INPUT_CONTEXT);
    [
        ("secondary-b", TextMark::Bold),
        ("secondary-i", TextMark::Italic),
        ("secondary-u", TextMark::Underline),
        ("secondary-shift-s", TextMark::Strike),
    ]
    .map(|(keys, mark)| KeyBinding::new(keys, FormatText { mark }, context))
}
