use selixyyap_core::keybinds::Key;
use selixyyap_settings::{Pressed, Side, key_name, scancode_named, trigger};

const NAMED: [(&str, &str); 15] = [
    ("enter", "Enter"),
    ("escape", "Escape"),
    ("tab", "Tab"),
    ("space", "Space"),
    ("backspace", "Backspace"),
    ("delete", "Delete"),
    ("insert", "Insert"),
    ("home", "Home"),
    ("end", "End"),
    ("pageup", "PageUp"),
    ("pagedown", "PageDown"),
    ("up", "ArrowUp"),
    ("down", "ArrowDown"),
    ("left", "ArrowLeft"),
    ("right", "ArrowRight"),
];

const PUNCTUATION: [(char, &str); 11] = [
    ('-', "Minus"),
    ('=', "Equal"),
    ('[', "BracketLeft"),
    (']', "BracketRight"),
    ('\\', "Backslash"),
    (';', "Semicolon"),
    ('\'', "Quote"),
    (',', "Comma"),
    ('.', "Period"),
    ('/', "Slash"),
    ('`', "Backquote"),
];

fn character_code(character: char) -> Option<String> {
    match character {
        'a'..='z' => Some(format!("Key{}", character.to_ascii_uppercase())),
        '0'..='9' => Some(format!("Digit{character}")),
        other => PUNCTUATION
            .iter()
            .find(|(punctuation, _)| *punctuation == other)
            .map(|(_, code)| (*code).to_owned()),
    }
}

fn function_code(key: &str) -> Option<String> {
    let number = key.strip_prefix('f')?.parse::<u8>().ok()?;
    (1..=24).contains(&number).then(|| format!("F{number}"))
}

pub(super) fn recorded(key: &str) -> Option<Key> {
    let named = NAMED
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, code)| (*code).to_owned())
        .or_else(|| function_code(key));
    let (code, pressed) = match &named {
        Some(code) => (code.clone(), Pressed::Named(code)),
        None => {
            let mut chars = key.chars();
            let (Some(character), None) = (chars.next(), chars.next()) else {
                return None;
            };
            (character_code(character)?, Pressed::Character(key))
        }
    };
    Some(Key {
        scancode: scancode_named(&code)?,
        name: key_name(pressed, Side::Standard, Some(&code)),
        trigger: trigger(pressed, Side::Standard),
    })
}

pub(super) fn modifier(name: &str) -> Option<Key> {
    let pressed = Pressed::Named(name);
    Some(Key {
        scancode: scancode_named(&format!("{name}Left"))?,
        name: key_name(pressed, Side::Left, None),
        trigger: trigger(pressed, Side::Left),
    })
}
