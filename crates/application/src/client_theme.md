# `client_theme.rs`

The Discord account's theme: the standard theme and the client theme (a
gradient) its settings keep, which follow it from device to device. See
docs/themes.md.

## `NITRO`

Nitro's `premium_type` the client themes need: Discord's perk lists
`CLIENT_THEMES` for this tier alone.

## `Application::set_client_theme`

Keeps `standard` and `client` on the account, and shows the client
theme at once, until the account's settings say it back.

## `Application::client_themes_locked`

Whether the account lacks the Nitro the client themes need, as its
`premium_type` tells; false while the account's tier isn't known.

## `Application::discord_standard_theme`

The standard theme the account's settings choose, when they say.

## `Application::client_theme`

The client theme the window shows: a preview or what was just
chosen, else the account's.

## `AppState::follow_client_theme`

Takes in the account's settings: its standard theme, and a client
theme shown meanwhile ends once the account says the same.
