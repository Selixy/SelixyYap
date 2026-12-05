# text

Les morceaux de texte et les parties d'un corps.

## Qui fait quoi

- `body.rs` : `Body` et ses méthodes.
- `part.rs` : `Shape` et `Part`, avec les émojis qu'elle contient.
- `run.rs` : `Run` et `with_places`.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `body.rs`

#### `Body`

A message's or topic's text, laid out.

#### `Body::jumbo`

Nothing but one to thirty emoji: they show large.

#### `Body::plain`

Its text as it shows, parts on lines of their own.

### `part.rs`

#### `Shape`

What a part is, as Discord sizes it.

#### `Shape::Heading`

`#` to `###`.

#### `Part`

One block of a body, with the space Discord's client leaves above it
(`margin`) and above it inside a quote's bar (`padding`).

#### `Part::plain`

Its text as it shows.

### `run.rs`

#### `Run`

A run of text in one style.

#### `Run::link`

Where a click goes: a web address, a mention's target, a spoiler.

#### `Run::color`

A mention's colour, `0xrrggbb`.

#### `Run::hidden`

A spoiler not yet revealed: covered, its link reveals it.

#### `Run::emoji`

A custom emoji: the address of its picture, and its `:name:`. Its
text is [`EMOJI_MARK`], which keeps its picture's room.

#### `with_places`

Each link in `body` written out as an address to a channel or a message
that `label` knows, drawn on a pill of the mention colour as its name,
as Discord's client does. A link with words of its own keeps them.

#### `EMOJI_MARK`

What stands in a custom emoji's place in text: a space an em wide, its
span sized to the picture.

#### `EMOJI_SCALE`

A custom emoji's picture against its text's size, as Discord's 22 px in
16 px text.
