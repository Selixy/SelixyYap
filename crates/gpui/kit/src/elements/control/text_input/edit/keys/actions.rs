use gpui::{Action, actions};

use crate::TextMotion;

actions!(
    text_input,
    [
        SelectAllText,
        CopyText,
        CutText,
        PasteText,
        SubmitText,
        InsertNewline,
        CancelText
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Action)]
#[action(namespace = text_input, no_json)]
pub struct MoveCursor {
    pub motion: TextMotion,
    pub select: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Action)]
#[action(namespace = text_input, no_json)]
pub struct EraseText {
    pub motion: TextMotion,
}
