use selixyyap_gpui_kit::Icon;

use crate::pages::inputs::keybinds::defaults::{Cap, Entry, Group};

pub(crate) const NAVIGATION: Group = Group {
    name: Some("settings.default_keybinds.navigation"),
    note: None,
    entries: &[
        Entry {
            action: "settings.default_keybinds.navigate_between_servers",
            combos: &[
                &[
                    Cap::Word("keybinds.ctrl"),
                    Cap::Word("keybinds.alt"),
                    Cap::Arrow(Icon::ArrowUp),
                ],
                &[
                    Cap::Word("keybinds.ctrl"),
                    Cap::Word("keybinds.alt"),
                    Cap::Arrow(Icon::ArrowDown),
                ],
            ],
        },
        Entry {
            action: "settings.default_keybinds.navigate_between_channels",
            combos: &[
                &[Cap::Word("keybinds.alt"), Cap::Arrow(Icon::ArrowUp)],
                &[Cap::Word("keybinds.alt"), Cap::Arrow(Icon::ArrowDown)],
            ],
        },
        Entry {
            action: "settings.default_keybinds.navigate_forward_and_backward_in_page_hi",
            combos: &[
                &[Cap::Word("keybinds.alt"), Cap::Arrow(Icon::ArrowLeft)],
                &[Cap::Word("keybinds.alt"), Cap::Arrow(Icon::ArrowRight)],
            ],
        },
        Entry {
            action: "settings.default_keybinds.navigate_between_unread_channels",
            combos: &[
                &[
                    Cap::Word("keybinds.alt"),
                    Cap::Word("keybinds.shift"),
                    Cap::Arrow(Icon::ArrowUp),
                ],
                &[
                    Cap::Word("keybinds.alt"),
                    Cap::Word("keybinds.shift"),
                    Cap::Arrow(Icon::ArrowDown),
                ],
            ],
        },
        Entry {
            action: "settings.default_keybinds.navigate_between_unread_channels_with_me",
            combos: &[
                &[
                    Cap::Word("keybinds.ctrl"),
                    Cap::Word("keybinds.shift"),
                    Cap::Word("keybinds.alt"),
                    Cap::Arrow(Icon::ArrowUp),
                ],
                &[
                    Cap::Word("keybinds.ctrl"),
                    Cap::Word("keybinds.shift"),
                    Cap::Word("keybinds.alt"),
                    Cap::Arrow(Icon::ArrowDown),
                ],
            ],
        },
        Entry {
            action: "settings.default_keybinds.jump_to_current_call",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Word("keybinds.alt"),
                Cap::Key("v"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_between_last_server_and_dms",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.alt"),
                Cap::Arrow(Icon::ArrowRight),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_quickswitcher",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("k"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.create_or_join_a_server",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("n"),
            ]],
        },
    ],
};
