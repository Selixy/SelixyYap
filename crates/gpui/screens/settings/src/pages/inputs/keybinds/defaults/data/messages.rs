use selixyyap_gpui_kit::Icon;

use crate::pages::inputs::keybinds::defaults::{Cap, Entry, Group};

pub(crate) const LIST: Group = Group {
    name: None,
    note: None,
    entries: &[Entry {
        action: "settings.default_keybinds.show_keyboard_shortcuts_list",
        combos: &[&[
            Cap::Word("keybinds.ctrl"),
            Cap::Key("/"),
        ]],
    }],
};

pub(crate) const MESSAGES: Group = Group {
    name: Some("common.messages"),
    note: Some("settings.default_keybinds.these_shortcuts_work_when_focused_on_a_m"),
    entries: &[
        Entry {
            action: "settings.default_keybinds.edit_message",
            combos: &[&[Cap::Key("e")]],
        },
        Entry {
            action: "common.delete_message",
            combos: &[&[Cap::Word("keybinds.backspace")]],
        },
        Entry {
            action: "menus.pin_message",
            combos: &[&[Cap::Key("p")]],
        },
        Entry {
            action: "settings.default_keybinds.add_reaction",
            combos: &[&[Cap::Key("+")]],
        },
        Entry {
            action: "common.reply",
            combos: &[&[Cap::Key("r")]],
        },
        Entry {
            action: "settings.default_keybinds.forward_message",
            combos: &[&[Cap::Key("f")]],
        },
        Entry {
            action: "settings.default_keybinds.dictate_message",
            combos: &[&[Cap::Key("s")]],
        },
        Entry {
            action: "menus.copy_text",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("c"),
            ]],
        },
        Entry {
            action: "common.mark_unread",
            combos: &[&[
                Cap::Word("keybinds.alt"),
                Cap::Word("keybinds.enter"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.focus_text_area",
            combos: &[&[Cap::Word("keybinds.escape")]],
        },
    ],
};

pub(crate) const DRAG: Group = Group {
    name: Some("settings.default_keybinds.drag_and_drop"),
    note: Some("settings.default_keybinds.these_shortcuts_work_on_a_draggable_obje"),
    entries: &[
        Entry {
            action: "settings.default_keybinds.start_drag_and_drop",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("d"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.move",
            combos: &[
                &[Cap::Arrow(Icon::ArrowUp)],
                &[Cap::Arrow(Icon::ArrowDown)],
            ],
        },
        Entry {
            action: "settings.default_keybinds.drop_item",
            combos: &[
                &[Cap::Word("keybinds.spacebar")],
                &[Cap::Word("keybinds.enter")],
            ],
        },
        Entry {
            action: "common.cancel",
            combos: &[&[Cap::Word("keybinds.escape")]],
        },
    ],
};
