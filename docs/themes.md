# Themes

Settings → Appearance shows the window in one of the themes SelixyYap comes with,
or one of the person's own. Each is a full set of the colours of `Theme` in
`selixyyap_core::theme` (`crates/common/theme/src/theme/`), plus whether it's
dark, which sets the scrollbars' shade and the colours worked out from the
others. The core holds the built-in ones as `BUILT_IN` and reads custom
themes and hex colours; `crates/ui/base/src/themes.rs` makes the chosen
one the kit's `Theme` (`crates/selixyyap-iced-kit/src/theme.rs`), which every
widget paints with. The
choice is kept in `layout.json` as `theme`, the theme's id, and applied
before the window's first frame, and again to a window made anew. With none
kept, the window shows Bonfire. An id SelixyYap doesn't know, or a deleted
theme's, shows Bonfire. The window-control command `theme ID` chooses and keeps
one as Appearance does.

## Discord's themes

Settings → Appearance opens with the Theme category, as Discord's: its four
standard themes (Ash, Dark, Onyx, Light), then its gradients, then the
account's own gradient. The standard themes are `STANDARD` in
`crates/common/theme/src/standard_theme.rs`, with the ids `discord-ash`,
`discord-dark`, `discord-onyx` and `discord-light` that `layout.json` stores;
their colours come from the CSS variables of Discord's web client, mapped as
Bonfire's are (Dark is Bonfire's). "Sync with computer" is not offered: the
window does not read the desktop's light or dark mode.

The gradients are the presets of `crates/common/theme/src/gradient/`: the
22 Discord lists, by id (0 to 23, the secret Memory Lane left out), each with
its name, angle, colours and stops. Vice City (id 23) shows only in its
campaign: offered until 2027-02-20 18:00 UTC, locked for an account without
Nitro from 2026-12-13 18:00 UTC, and kept visible if the account already has
it. The gradients show only with a linked Discord account, since the choice is
kept there.

A gradient or standard theme chosen here sets the local theme (a gradient
takes Dark or Light by the base it was made for) and is written to the
account. The own gradient has an editor in place of the category: one to five
colours (`#5865F2` to start), a direction from 0 to 360 degrees (with more than
one colour), an intensity from 0 to 100 (`base_mix`, 74 to start), Dark or
Light mode, Reset, and Apply. Each change shows in the window at once.

### Nitro

The client themes need Nitro (`premium_type` 2). Without it the gradients show
with a lock; a click shows the gradient in the window without keeping it, and
the category's Preview Theme and Unlock with Nitro buttons appear (the second
sends to discord.com/nitro: nothing is sold here). In the editor Apply becomes
Get Nitro. The preview ends when another theme is chosen, Appearance is left
or Settings close. While the account's tier is unknown nothing is locked.

In the GPUI window's Appearance
(`crates/gpui/screens/settings/src/pages/appearance/themes/`), the Theme
category is the four standard themes, then the gradients' grid with a tile
for each listed preset (and Vice City while its campaign shows it, or while it
is the one shown), then the App themes grid. A gradient tile is locked when
`Application::gradient_locked` says so: the account lacks Nitro, or it is Vice
City and the campaign has locked it for the account. A click on a locked
tile shows the gradient without keeping it (`Action::ShowClientTheme`); on an
unlocked one, it keeps it on the account (`Action::SetClientTheme`) and
chooses the matching standard theme (Dark or Light, by the preset's base) as the
local one. Without Nitro, Preview Theme (which shows the gradient already shown, else
the first preset) and Unlock with Nitro (which opens discord.com/nitro) are above the
grid. A standard theme or an App theme is kept on click; an App theme turns
the client theme off for the window (`own_theme`). The preview ends
(`Application::previewing_client_theme` says one is showing) when Settings
close or another section of Settings is opened. The own gradient's editor and
the custom theme editor are not in this window.

### App themes

SelixyYap's own ten themes and the person's custom themes, with New theme and
the editor below, are in their own category, App themes, under Discord's.
They work as before: a click shows one and keeps it in `layout.json`.

## Discord client themes

A Discord account whose settings choose a client theme (Nitro's gradient
themes: one of Discord's presets, or the person's own colours) shows it as
Discord's client does. The discord service reads it from
`PreloadedUserSettings.appearance.client_theme_settings`
(`crates/selixyyap-discord/src/client_theme.rs`) and carries it on the
account; `crates/common/theme/src/gradient/` works out what Discord's web
client works out from it, the presets as its bundle defines them:

- The gradient spans the whole window (Discord fixes it to the viewport), and
  each ground lays an overlay over it at its level's opacity: black on the
  dark theme, white on the light one. The seven levels are the server list,
  the channel list, the member list, the chat, a higher level, the title bar
  and the highest, which the account card and the composer take. A preset on the dark
  theme takes 0.9, 0.85, 0.8, 0.8, 0.75, 0.7 and 0.65; on the light theme
  0.85, 0.8, 0.75, 0.85, 0.7, 0.65 and 0.95. Vice City keeps 0.8 of those
  (`VICE_CITY_OPACITY`). A custom gradient's `base_mix` sets them as
  Discord's formula does, one for the dark theme and one for the light.
- A base colour is mixed into surfaces in OKLab, as `color-mix` does: for a
  preset 50% of it, and the same share for lines; for a custom gradient the
  base's share follows `base_mix` and lines take 5%
  (`border_amount`). On the dark theme the base is the darker end fully
  saturated at 5% lightness; on the light theme the lighter end fully
  saturated at 90%. A text colour is mixed into text, 38% for a preset, 30%
  (dark) or 40% (light) for a custom gradient.
- Grounds that can't let the gradient through (popovers, panels drawn on
  their own) take the colour their overlay makes over the gradient's middle;
  hovers and selections are washes over whatever is under them.
- Fields take the gradient's colour as Discord's do: the composer and the
  disabled bars (`.channelTextArea` over a custom theme uses
  `--background-gradient-highest`, the account card's ground) are the account
  card's colour, other inputs (`--input-background-default`, black at 8%, 2%
  on a light theme) are the chat's colour with that black over it, and their
  outline is `--app-frame-border`, a 12% wash of the theme's overlay colour
  with the base mixed in.

These formulas are defined once, in `crates/common/theme/src/backdrop/`, which
both windows use: `color/` (`Rgba`
and `oklab_mix`, the OKLab mix of `color-mix`), `css/` (`levels.rs`, the
opacities per level for a preset and a custom gradient, dark and light, and
`line.rs`, a `linear-gradient`'s direction, length and the fraction of a
point of the window along it), `rules.rs` (the opacities and washes shared by
fields, their outline, hovers and selections, and `solid`, the colour of an
opaque ground laid over the middle of the gradient) and `over.rs`, which
applies a `Gradient` to a `Theme`: surfaces, lines (at their own rate) and
texts mixed, the rail, sidebar and chat as opaque colours (the gradient's
average under the level's opacity), the hover washes and the field.

In the GPUI window the client theme is followed from the account
(`crates/gpui/app/src/window/shell/theme.rs`): when the account's client
theme or the kit's dark or light changes, the window asks the application
for its gradient (`Application::client_gradient`, which works it out for the
dark or the light theme, in `crates/application/src/client_gradients.rs`)
and hands it to the kit (`set_backdrop`), which shows the chosen theme with
`over` applied, worked out once per change (`shown`). A SelixyYap theme chosen
in Appearance (`own_theme`) paints no gradient. A standard theme changed from
another device becomes the local theme, unless an own theme is chosen.
The gradient is painted by `crates/gpui/kit/src/theme/ground/`: `Level` names
the seven levels and the theme colour each falls back to; `ground(cx, level,
fallback)` gives a zone's container, a flat `fallback` ground without a client
theme and, with one, a layer that paints the window-fixed gradient under the
level's opacity, mixed in sRGB as CSS does, once per level; `rounded_ground`
adds the container's corners. Each zone's paint takes the zone's bounds: the
angle and the stops are worked out again from the CSS line
(`backdrop::css`) so GPUI's shader finds the gradient fixed to the window.
The grounds are opaque, so nested levels replace one another rather than add
up. `gradient_layers` paints a gradient alone, as the previews do.

It follows the account: choosing another client theme on another device
changes it here too.

The account's choice is both read and written. Its settings'
`appearance.theme` (Ash, Dark, Onyx or Light) and
`appearance.client_theme_settings` (a preset id, or custom colours, stops,
angle and base mix) are read into the account snapshot as `standard_theme` and
`client_theme` (`crates/selixyyap-discord/src/client_theme.rs`). The core's
`Action::SetClientTheme` writes both for every device of the account, keeping
the rest of `appearance` as it was, and shows the choice at once until the
account's settings say the same; if Discord refuses, the window shows the
account's theme again and a notice says so. `Action::ShowClientTheme` shows a
gradient without keeping it.

## Custom themes

New theme opens an editor on a copy of the theme shown; START FROM swaps it
for a copy of any other. The editor lists every colour by its name
(`Theme::NAMES`, with `-` for `_`), with a swatch and its hex, which takes
`#rgb`, `#rrggbb` or
`#rrggbbaa` and marks anything else. Each change shows at once, so the whole
window is the preview. Save keeps the theme and chooses it; Cancel, leaving
Appearance or closing settings shows the theme from before. A saved theme's
card has a pencil that opens it again to rename, change or delete it;
deleting the chosen one shows Bonfire. Closing the window to the
[tray](tray.md) closes Settings, so it drops the unsaved edit too.

`layout.json` keeps them in `custom_themes`, in the order Appearance shows
them after the built-in ones:

```json
{
  "id": "custom:1",
  "name": "Plum",
  "base": "nord",
  "dark": true,
  "colours": { "rail": "#111215", "chat": "#2a1a3a", "row-hover": "#1a1b20" }
}
```

`base` is the built-in theme the first copy came from (a copy of a custom
theme takes its base). SelixyYap writes every colour, but a colour that's missing,
such as one added in a later version, or that isn't a colour, takes the
base's value, and a name SelixyYap doesn't know is ignored, so themes survive new
colours. Ids are `custom:` and a number, and no built-in id has a colon, so
they can't collide; on reading, SelixyYap gives a fresh one to any custom theme
whose id isn't of that form or repeats another's. The editor's fields exist
only while it's open; otherwise a custom theme costs its parsed colours and a
card.

| Theme | Id | Dark | Accent | From |
| --- | --- | --- | --- | --- |
| Bonfire | `bonfire` | yes | blurple | Discord's Dark theme, the default |
| Catppuccin Mocha | `catppuccin-mocha` | yes | mauve | [Catppuccin](https://github.com/catppuccin/catppuccin) |
| Dracula | `dracula` | yes | purple | [Dracula](https://draculatheme.com/contribute) |
| Nord | `nord` | yes | frost nord8 | [Nord](https://www.nordtheme.com/docs/colors-and-palettes) |
| Gruvbox Dark | `gruvbox-dark` | yes | orange | [Gruvbox](https://github.com/morhetz/gruvbox) |
| Tokyo Night | `tokyo-night` | yes | blue | [Tokyo Night](https://github.com/tokyo-night/tokyo-night-vscode-theme), Night style |
| Catppuccin Latte | `catppuccin-latte` | no | mauve | [Catppuccin](https://github.com/catppuccin/catppuccin) |
| Rosé Pine Dawn | `rose-pine-dawn` | no | rose | [Rosé Pine](https://rosepinetheme.com/palette/) |
| Sakura | `sakura` | no | blossom pink | SelixyYap's own |

The palettes of Catppuccin, Dracula, Nord, Gruvbox, Tokyo Night and Rosé Pine
are published under the MIT licence; thanks to their authors. For Tokyo
Night, the steps between its grounds and text (bg_highlight, fg_gutter, dark3,
dark5) are named as folke's tokyonight.nvim names them. SelixyYap takes their
colours, not their names for UI parts, so each mapping is SelixyYap's:

- The ground steps go rail, sidebar, chat from the deepest to the one text
  sits on, with raised surfaces (popovers, reactions, stage tiles) and the
  composer one step off the chat. Where a palette has no shade below its
  background (Nord's nord0, Tokyo Night's bg_dark), the rail, panel and edge
  darken it, and hover and some row grounds are halfway mixes of two palette
  colours.
- Text, secondary, muted and faint take the palette's text ramp; faint keeps
  at least 2.5:1 against the sidebar.
- Content on the accent and on red (on-accent, on-danger) takes the palette's
  darkest or lightest colour, whichever reads; on pastel accents, as in
  Catppuccin and Tokyo Night, that's dark.
- Light themes wash hovers with a dark overlay (black, or the palette's text
  colour) instead of white, sweep skeletons with a white band, and draw the
  tooltip light, since its text is the theme's text colour.
- Scrollbar thumbs (scrollbar-thin, scrollbar-auto) take faint. The four
  Discord themes take `--scrollbar-thin-thumb` and `--scrollbar-auto-thumb`
  of their class (neutral-38 and 36 for Ash, 45 and 43 for Dark, 47 for Onyx,
  32 and 31 for Light); a client theme mixes them with its base colour, as
  it does raised surfaces.

`surface-highest` (`--background-surface-highest`) and `border-normal`
(`--border-normal`) are Discord's own: Ash `#3f4048`, Dark `#2c2d32`, Onyx
`#17181b`, Light `#ffffff`, with the border the grey `#97979f` at 20 %, 20 %,
24 % and 40 %. The other themes take raised and line; a client theme mixes
them with its base colour like the rest. The Jump to present pill and the
older-messages bar use them.

Bonfire maps Discord's Dark theme from the CSS variables of its web client
(`.theme-dark` with `.theme-darker`, which is what its settings call Dark;
`.theme-dark` alone is Ash, `.theme-midnight` Onyx), read from the public
bundle: the rail and sidebar are `--background-base-lowest` (#121214), the chat
`--background-base-lower` (#1a1a1e), the account panel and composer
`--background-base-low` (#202024), raised surfaces and the tooltip
`--background-surface-high` (#242429), text `--text-default`, muted
`--text-muted`, links `--text-link`, the accent
`--control-primary-background-default` (blurple, #5865f2, hover #4452bb, white
on it), red `--control-critical-primary-background-default` (#d22d39), live
`--status-positive`, and hovers, selections, lines and secondary buttons the
`--interactive-background-*`, `--border-subtle` and
`--control-secondary-background-*` washes laid over their grounds. It carries
no Discord name or logo.

A few things that Discord's client draws off its palette, Bonfire draws in
the inks measured from it (`Theme::bonfire` in the core, `bonfire` on the
kit's theme): a mention's text, the channel list's names and glyphs, a
message's time, the header's search box and the Jump to present pill. A
custom theme made from Bonfire keeps them while its link colour is
Bonfire's; every other theme draws those from its own colours.

Discord role colours stay as servers set them, and some read faintly on a
light theme; SelixyYap doesn't adjust them yet.

## Grounds

Panels never choose a colour of their own by testing which theme is on. The
kit's `Theme::grounds` (`crates/selixyyap-iced-kit/src/grounds/`) holds the
semantic grounds, worked out once per theme by `Grounds::of`:

- Discord's dark theme (Bonfire, with no backdrop) gets Discord's measured
  values, each defined once in `grounds/discord.rs`.
- Any other theme gets its own colours (`grounds/own.rs`).
- Over a client theme's gradient, every theme gets its palette, and the
  Active Now pane is the black its level lays over the gradient while its
  cards, heads and edges are washes that lift it by what Discord's own
  values lift its pane (`grounds/own.rs`): the gradient shows through.

The tokens: `pane`, `pane_line` (Active Now's side pane); `card`,
`card_head`, `card_head_ring`, `card_edge` (its cards); `input`,
`input_search`, `input_line`, `input_rim` (search and add-friend fields);
`tab_chosen`; `dot_bar`, `dot_rule`; `button_rest`; `pill`, `pill_edge`,
`pill_ink` (Jump to present); `tip`; `embed`, `embed_bar`, `embed_line`;
`menu_edge`, `menu_rule`; `danger_row`.

The rule: no theme colour in a panel. A panel reads `theme.grounds.<token>`
(or another `Theme` colour); a ground it needs that no token holds becomes a
token in `Grounds`, with its Discord value in `discord.rs` and its palette
source in `palette.rs`. A colour that belongs to one Discord element and does
not follow the theme (a status dot, a logo, a mention's gold) stays a named
constant beside the element that draws it.
