# `afk.rs`

The account's AFK timeout, how long nobody uses a client before Discord
sends the account's notifications to its phone, as `voice_and_video`
keeps it in the settings.

## `write_timeout`

Base64 settings holding the whole of `voice_and_video` from `current`,
the account's settings, with the timeout set to `seconds`. A PATCH puts
each top-level field it carries in place of the old one, so the rest of
it has to come along.
