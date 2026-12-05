use crate::pages::inputs::keybinds::defaults::{Cap, Entry, Group};

pub(crate) const VOICE: Group = Group {
    name: Some("settings.default_keybinds.voice_and_video"),
    note: None,
    entries: &[
        Entry {
            action: "settings.default_keybinds.toggle_mute",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("m"),
            ]],
        },
        Entry {
            action: "keybinds.toggle_deafen",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("d"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.accept_call",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.enter"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.decline_call",
            combos: &[&[Cap::Word("keybinds.escape")]],
        },
        Entry {
            action: "settings.default_keybinds.start_a_call",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("'"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_soundboard",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("b"),
            ]],
        },
    ],
};

pub(crate) const MISC: Group = Group {
    name: Some("settings.default_keybinds.miscellaneous"),
    note: None,
    entries: &[
        Entry {
            action: "settings.default_keybinds.get_help",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("h"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.search",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("f"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.open_context_menu",
            combos: &[&[
                Cap::Word("keybinds.shift"),
                Cap::Key("f10"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.listen_to_lo_fi_beats_with_wumpus",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.alt"),
                Cap::Word("keybinds.shift"),
                Cap::Key("w"),
            ]],
        },
    ],
};
