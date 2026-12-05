# `developer_mode.rs`

The account's Developer Mode, as Discord's user settings keep it: the
`appearance` of `PreloadedUserSettings`, and in it `developer_mode`, which
makes menus offer Copy ID.

## `DEVELOPER_MODE`

`AppearanceSettings.developer_mode`, a `bool`.

## `read`

Whether the settings, base64 `PreloadedUserSettings` as READY's
`user_settings_proto` or a USER_SETTINGS_PROTO_UPDATE carries them, turn
Developer Mode on; `None` when they carry no `appearance`, which a partial
update leaves out, and a bool left out of one that's there is off.

## `write`

`appearance`, the message as the account keeps it, with Developer Mode
set to `on` and the rest of it as it was, unknown fields too.
