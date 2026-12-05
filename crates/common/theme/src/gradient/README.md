# gradient

- Qui : le dégradé du thème client d'un compte Discord.
  - `model.rs` : `Gradient` et `Overlays`.
  - `presets/` : les préréglages de Discord, leur liste et la campagne Vice City.
  - `make/` : le calcul du dégradé d'un préréglage ou de celui de la personne (`of`, `of_scheme`).
  - `tests.rs` : les tests.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

The gradient a Discord account's client theme paints the window's
grounds over: one of Discord's presets, read from its web client's bundle
(`BG_GRADIENT_*` and each preset's stops and angle), or the person's own.
See docs/themes.md.

### `PRESET_BASE_AMOUNT`

How much a preset mixes its colours into the theme's surfaces and text,
as Discord's client gives them (`baseMixAmount`, `textMixAmount`).

### `VICE_CITY_OPACITY`

The share of the overlays Discord's client keeps for Vice City
(`unsupported_overlayOpacityMultiplier`).

### `Gradient`

A gradient behind the window's grounds, and what Discord's client works
out from it for the rest of the window.

### `Gradient::angle`

Its angle in degrees, as CSS takes it: 0 runs upward, 90 rightward.

### `Gradient::stops`

Its colours, each with where it stops from 0 to 1.

### `Gradient::dark`

Discord made it for its dark theme rather than its light one.

### `Gradient::base`

The colour mixed into the theme's surfaces, and how much of it, as
CSS's `color-mix` takes a second colour's percentage over a first
one at 100%.

### `Gradient::text`

The colour mixed into the theme's text, and how much.

### `Gradient::border_amount`

How much of the base colour the lines and outlines mix in: a preset's
base amount, 5% for the person's own gradient
(`--custom-theme-border-color-amount`).

### `Gradient::overlay`

The colour laid over the gradient at each level: black on the dark
theme, white on the light one.

### `Gradient::overlays`

The black laid over the gradient at each level of ground.

### `Overlays`

How opaque the black laid over the gradient is, from 0 to 1, at each of
Discord's levels of ground: the server list is the lowest, the channel
list lower, the member list low; the chat has its own; the title bar is
higher.

### `Preset`

One of Discord's gradients.

### `Preset::name`

Its name in Discord's settings, to show with `tr`.

### `Preset::angle`

Its angle in degrees, as CSS takes it.

### `Preset::dark`

Discord made it for its dark theme rather than its light one.

### `Preset::stops`

Its colours, each with where it stops from 0 to 1.

### `LISTED`

The ids of the gradients Discord's settings list, in its order: the
secret Memory Lane (16) and the campaign's Vice City (23) are left out.

### `VICE_CITY`

The id of Vice City, Discord's campaign gradient.

### `VICE_CITY_ENDS`

When Vice City stops being offered to an account with Nitro, and to one
without, as Discord's client works it out (Unix seconds): 2027-02-20
18:00 UTC; for the account without Nitro it locks from 2026-12-13
18:00 UTC.

### `Campaign`

Where Vice City stands for an account: offered, offered but locked, or
not there.

### `vice_city`

Vice City's state at `now`, Unix seconds, for an account with Nitro or
without it.

### `of_scheme`

The gradient `theme` names, as Discord's client paints it for the dark or the
light theme: `of` is its dark form.

### `listed`

The gradients Discord's settings list, in its order.

### `preset`

The gradient with this id.

### `of`

The gradient `theme` names; none for a preset SelixyYap doesn't know or a
custom one without a colour that parses.

### `preset_gradient`

A preset as Discord's client themes it: its base and text colours from
its first and last colours.

### `base_and_text`

Discord's base and text colours for the dark theme from a gradient's
two ends: the darker end, fully saturated at 5% lightness; the lighter,
fully saturated and light.

### `custom_gradient`

The person's own gradient, as Discord's client themes it: its colours
spread evenly where it gives no stops, and `base_mix` setting how much
of the theme stays over it.

### `luminance`

A colour's relative luminance, as WCAG defines it.

### `hsl`

A colour's hue in degrees (0 for a grey), saturation and lightness.

### `from_hsl`

The colour of a hue in degrees, saturation and lightness.

### `PRESETS`

Discord's gradients, by id.
