# `mod.rs` (2)

## `Application::follow_server_settings`

Keeps the open settings to what this account may still change, as
a new snapshot says: they close once it may change nothing, or the
server is gone, and the page follows a name or icon changed
elsewhere that the draft didn't.

## `Application::settings_channels`

The text channels a server's system messages may go to, or its
voice channels for the inactive channel: each Discord id and name,
in the sidebar's order.

## `load`

Asks Discord for a page.
