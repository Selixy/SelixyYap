# crates/protocol/discord/src/emoji

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `names.rs`

The Unicode emoji Discord names differently from GitHub's shortcodes, by
Discord's name, sorted. Written by `scripts/discord-emoji-names` from
emojibase-data 15.3.0 (MIT); see there.

#### `FIRST`

Each emoji's first name, by the emoji, sorted, where it isn't GitHub's
first shortcode: the one Discord's settings keep a favourite by.
