use crate::pages::inputs::keybinds::defaults::{Cap, Entry, Group};

pub(crate) const CHAT: Group = Group {
    name: Some("settings.default_keybinds.chat"),
    note: None,
    entries: &[
        Entry {
            action: "settings.default_keybinds.mark_server_as_read",
            combos: &[&[
                Cap::Word("keybinds.shift"),
                Cap::Word("keybinds.escape"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.mark_channel_as_read",
            combos: &[&[Cap::Word("keybinds.escape")]],
        },
        Entry {
            action: "settings.default_keybinds.create_group_dm",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("t"),
            ]],
        },
        Entry {
            action: "common.create_thread",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Word("keybinds.alt"),
                Cap::Key("n"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_pinned_messages",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("p"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_inbox",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("i"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.mark_inbox_channels_as_read",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("e"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_member_list_or_text_chat_in_voice",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("u"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_emoji_picker",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("e"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_gif_picker",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("g"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.toggle_sticker_picker",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Key("s"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.scroll_chat_up_or_down",
            combos: &[
                &[Cap::Word("keybinds.page_up")],
                &[Cap::Word("keybinds.page_down")],
            ],
        },
        Entry {
            action: "settings.default_keybinds.jump_to_oldest_unread_message",
            combos: &[&[
                Cap::Word("keybinds.shift"),
                Cap::Word("keybinds.page_up"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.focus_text_area",
            combos: &[&[Cap::Word("keybinds.any_key")]],
        },
        Entry {
            action: "settings.default_keybinds.upload_a_file",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("u"),
            ]],
        },
        Entry {
            action: "settings.default_keybinds.copy_channel_link",
            combos: &[&[
                Cap::Word("keybinds.ctrl"),
                Cap::Word("keybinds.shift"),
                Cap::Key("l"),
            ]],
        },
    ],
};
