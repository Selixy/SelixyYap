# `privacy.rs`

Changing the account's privacy settings.

## `Discord::change_privacy`

Makes `change` to the account's privacy settings, everywhere it is signed in. What
lies in `text_and_images` is written with the display's changes, from the message as
they have it; the rest starts from the settings as Discord has them now. They come
back in USER_SETTINGS_PROTO_UPDATE.
