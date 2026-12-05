# theme

- Qui : les couleurs de la fenêtre en données.
  - `colour/` : `Colour`, ses constructeurs, ses parties et sa lecture ou écriture en hexadécimal (`parse`, `hex`).
  - `shape.rs` : `Theme` (une couleur par jeton), `token`.
  - `builtin/` : les thèmes livrés (`BUILT_IN`, `DEFAULT`, `find`).
  - `custom/` : les thèmes de la personne (`Custom`), leur enregistrement, leurs identifiants et `lookup`, `chosen`, `starts`.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

The window's colours as data: a full set of them, the themes SelixyYap
comes with, and the person's own as `layout.json` keeps them. The window
paints with them in its own colour type; see docs/themes.md.

### `Colour`

A colour as `0xaarrggbb`.

### `Colour::rgb`

Opaque `#rrggbb`.

### `Colour::rgba`

`#rrggbbaa`: a colour with its alpha last.

### `Colour::from_argb`

From `0xaarrggbb`.

### `Colour::rgb_part`

`0xrrggbb`, without the alpha.

### `theme`

Declares `Theme` with one field per colour.

### `Theme`

A full set of the window's colours, and whether they make a dark
theme.

### `Theme::NAMES`

Each colour's name, as `layout.json` has it but with `_` for
`-`, in the order of [`Self::colour`].

### `BONFIRE`

Discord's own dark theme (Dark, `.theme-dark` with `.theme-darker` in its
web client's CSS) on SelixyYap's surfaces, with blurple for the accent.

### `CATPPUCCIN_MOCHA`

Catppuccin's darkest flavour, with mauve for the accent.

### `CATPPUCCIN_LATTE`

Catppuccin's light flavour, with mauve for the accent.

### `DRACULA`

Dracula, with purple for the accent.

### `NORD`

Nord's Polar Night and Snow Storm, with frost for the accent. Polar
Night has no shade below nord0, so the rail and sidebar darken it.

### `GRUVBOX_DARK`

Gruvbox's dark palette at medium contrast, with orange for the accent.

### `TOKYO_NIGHT`

Tokyo Night, the Night style, with blue for the accent.

### `ROSE_PINE_DAWN`

Rosé Pine's light variant, with rose for the accent.

### `SAKURA`

SelixyYap's own: cherry blossom on rice paper, pink on a pale pink ground.

### `Theme::bonfire`

Whether it's Bonfire, or a theme of the person's own made from it:
dark, with Bonfire's link colour. Bonfire draws a few things in
Discord's measured inks rather than its palette's.

### `Theme::mention`

The colour of a mention without one of its own: the link colour,
but Bonfire draws a mention's text as Discord's dark theme does, a
light blurple.

### `BuiltIn`

A theme SelixyYap comes with: the id a layout stores and the name Appearance
shows.

### `BUILT_IN`

The themes SelixyYap comes with, as Appearance lists them: the dark ones, then
the light ones. The palettes credited in docs/themes.md are MIT licensed.

### `lookup`

A theme Appearance offers, built in or the person's own, and its id.

### `token`

A colour's name as `layout.json` has it.

### `token_index`

Where a colour named as `layout.json` has it is in [`Theme::colour`].

### `parse`

A colour written `#rgb`, `#rrggbb` or `#rrggbbaa`.

### `hex`

A colour as `#rrggbb`, or `#rrggbbaa` when it isn't opaque.

### `Custom`

One of the person's own themes, as a layout keeps it.

### `Custom::id`

`custom:` and a number: no built-in id has a colon. See [`tidy`].

### `Custom::base`

The built-in theme it began as a copy of, whose colours stand in for
any it doesn't name, such as one added since it was saved.

### `Stored`

A custom theme in `layout.json`: each colour as text, by its name as
[`token`] gives it.

### `custom_number`

The number in a custom theme's id, if it's one SelixyYap gives.

### `new_id`

An id for a new custom theme, after those there are.

### `tidy`

Gives a new id to each custom theme from `layout.json` whose id SelixyYap
wouldn't have given, or that another has, so that ids stay apart from
the built-in ones and from each other.

### `Start`

A theme a new one can start as.

### `Start::base`

The built-in theme it is or began as.

### `starts`

What a new theme can start as: every theme Appearance offers, in its
order.
