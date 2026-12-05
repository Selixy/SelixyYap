# parse

L'analyse du Markdown et des émojis dans un corps.

## Qui fait quoi

- `emoji.rs` : `with_emoji` et `link_emoji`.
- `parse.rs` : `parse`, l'analyse d'un texte en corps.
- `plain.rs` : `plain` et `plain_mentioned`, le texte sans Markdown.
- `shortcode.rs` : les émojis par leur nom court (`could_be_emoji`, `emoji_at`, `shortcode_at`).

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `emoji.rs`

#### `with_emoji`

Each of `emoji` (custom emoji, by their `:name:`) in `body`'s text, out
of code, in a run of its own that its picture fills; nothing but emoji
shows large, as Discord's client does.

#### `link_emoji`

Each emoji in `body`'s text, out of code, links and spoilers, linked to
its card: a custom one of `custom` ([`with_emoji`] put in runs of their
own), and each Unicode one the client `drawn` in a run of its own. A
shortcode sent unexpanded, such as `:sob:`, shows as its emoji, as
Discord's client draws one.

### `parse.rs`

#### `parse`

`markdown` laid out: mentions linked in their colour (`link_color` for
those without one), spoilers covered but those `revealed` says were
clicked, counted through the message `item`.

### `plain.rs`

#### `plain`

Text without Markdown, as typed, its web addresses linked.

#### `plain_mentioned`

Text as typed, with its mentions shown as Discord's are: a messenger's
messages are plain text, so their mentions take this way in rather than
through Markdown. A mention is drawn where `at` says its text stands.

### `shortcode.rs`

#### `could_be_emoji`

Whether an emoji could start at `character`: emoji are beyond ASCII,
but the digits 0 to 9, `#` and `*` begin keycaps.

#### `emoji_at`

The length of the longest emoji `text` starts with, or 0.

#### `shortcode_at`

The emoji `text` names at its start between colons, such as `:sob:`,
and how many bytes that name takes.
