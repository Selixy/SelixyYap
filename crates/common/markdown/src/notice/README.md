# notice

Les notices, le style en ligne et le texte d'émojis seul.

## Qui fait quoi

- `inline.rs` : `Style`, `inline` et `font_color`.
- `notice.rs` : `notice` et `spacing`, la notice d'un message.
- `only.rs` : `only_emoji` et `ends_in_text`.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `inline.rs`

#### `Style`

The style the parser is in.

#### `inline`

Inline Markdown as runs. Paragraphs and list items keep the line breaks
between them as typed; block syntax Discord hasn't shows as typed.

#### `font_color`

The colour of a `<font color="#rrggbb">` tag.

### `notice.rs`

#### `AUTHOR_LINK`

What a link in the timeline's text leads to.

#### `notice`

A notice as Discord's client words it: its author's name in bold in
their colour (`text`, the theme's, without one), opening their card;
what it tells of, a pin's with links to the message and to the pinned
messages; then when, which shows in `muted`.

#### `spacing`

The space above block `index` and inside its quote's bar, as Discord's
client spaces them: a heading has 16 px above (less as the first), 8 px
below; code 6 px above; a quote 4 px around its bar.

### `only.rs`

#### `only_emoji`

Whether `text` is one to thirty emoji and nothing else but spaces, which
Discord's client shows large.

#### `ends_in_text`

Whether part `index` is the body's last and is text a word can follow.

`title.rs` : `poll_title`, la question d'un sondage clos coupée à 50 caractères comme le web.
