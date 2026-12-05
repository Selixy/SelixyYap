use gpui::{App, Global, KeyBinding};

use super::actions::{
    CancelText, CopyText, CutText, EraseText, InsertNewline, MoveCursor, PasteText, SelectAllText,
    SubmitText,
};
use crate::{TextMotion, elements::control::text_input::edit::format_bindings};

pub const TEXT_INPUT_CONTEXT: &str = "TextInput";

const WORD_KEY: &str = if cfg!(target_os = "macos") {
    "alt"
} else {
    "ctrl"
};

struct Bound;

impl Global for Bound {}

fn motions() -> Vec<(String, TextMotion)> {
    vec![
        ("left".to_owned(), TextMotion::Left),
        ("right".to_owned(), TextMotion::Right),
        ("up".to_owned(), TextMotion::Up),
        ("down".to_owned(), TextMotion::Down),
        ("home".to_owned(), TextMotion::LineStart),
        ("end".to_owned(), TextMotion::LineEnd),
        (format!("{WORD_KEY}-left"), TextMotion::WordLeft),
        (format!("{WORD_KEY}-right"), TextMotion::WordRight),
        ("secondary-home".to_owned(), TextMotion::Start),
        ("secondary-end".to_owned(), TextMotion::End),
    ]
}

fn movement_bindings() -> impl Iterator<Item = KeyBinding> {
    let context = Some(TEXT_INPUT_CONTEXT);
    motions().into_iter().flat_map(move |(key, motion)| {
        let moving = MoveCursor {
            motion,
            select: false,
        };
        let selecting = MoveCursor {
            motion,
            select: true,
        };
        [
            KeyBinding::new(&key, moving, context),
            KeyBinding::new(&format!("shift-{key}"), selecting, context),
        ]
    })
}

fn erase_bindings() -> impl Iterator<Item = KeyBinding> {
    [
        ("backspace".to_owned(), TextMotion::Left),
        ("shift-backspace".to_owned(), TextMotion::Left),
        ("delete".to_owned(), TextMotion::Right),
        (format!("{WORD_KEY}-backspace"), TextMotion::WordLeft),
        (format!("{WORD_KEY}-delete"), TextMotion::WordRight),
    ]
    .into_iter()
    .map(|(key, motion)| KeyBinding::new(&key, EraseText { motion }, Some(TEXT_INPUT_CONTEXT)))
}

fn command_bindings() -> [KeyBinding; 7] {
    let context = Some(TEXT_INPUT_CONTEXT);
    [
        KeyBinding::new("secondary-a", SelectAllText, context),
        KeyBinding::new("secondary-c", CopyText, context),
        KeyBinding::new("secondary-x", CutText, context),
        KeyBinding::new("secondary-v", PasteText, context),
        KeyBinding::new("enter", SubmitText, context),
        KeyBinding::new("shift-enter", InsertNewline, context),
        KeyBinding::new("escape", CancelText, context),
    ]
}

pub(crate) fn bind_keys(cx: &mut App) {
    if cx.has_global::<Bound>() {
        return;
    }
    cx.set_global(Bound);
    cx.bind_keys(
        movement_bindings()
            .chain(erase_bindings())
            .chain(command_bindings())
            .chain(format_bindings()),
    );
}
