# `client_theme.rs`

The account's client theme, as Discord's user settings keep it: one of
Discord's gradient presets, or a gradient of the person's own colours.
The settings are `PreloadedUserSettings`; the theme is its `appearance`,
and in it `client_theme_settings`.

## `APPEARANCE`

`PreloadedUserSettings.appearance`, an `AppearanceSettings`.

## `THEME`

`AppearanceSettings.theme`, a `Theme` enum.

## `CLIENT_THEME`

`AppearanceSettings.client_theme_settings`, a `ClientThemeSettings`.

## `PRESET`

`ClientThemeSettings.background_gradient_preset_id`, a `UInt32Value`.

## `CUSTOM`

`ClientThemeSettings.custom_user_theme_settings`, a
`CustomUserThemeSettings`.

## `CUSTOM_COLOURS`

`CustomUserThemeSettings`' fields: its colours as hex strings, where each
stops in percent, the gradient's angle in degrees, and how much of the
base theme's grounds is laid over it, in percent.

## `Standard`

One of Discord's four standard themes, as `AppearanceSettings.theme`
holds them.

## `Standard::Ash`

`DARK`, 1: what Discord's client names Ash.

## `Standard::Light`

`LIGHT`, 2.

## `Standard::Dark`

`DARKER`, 3: what its settings call Dark.

## `Standard::Onyx`

`MIDNIGHT`, 4: what its settings call Onyx.

## `Standard::proto`

The enum's value.

## `Standard::from_proto`

`UNSET`, 0, and values this version doesn't know read as Ash, as
Discord's client reads them.

## `CustomTheme`

A gradient the person made with Nitro.

Its stops are never NaN: Discord writes percentages.

## `CustomTheme::colours`

`#rrggbb` colours, in order.

## `CustomTheme::stops`

Where each colour stops, in percent along the gradient.

## `CustomTheme::angle`

The gradient's angle, in degrees, as CSS takes it.

## `CustomTheme::base_mix`

How much of the base theme's grounds covers the gradient, in percent.

## `ClientTheme`

The account's client theme.

## `ClientTheme::Preset`

One of Discord's gradients, by its id.

## `ClientTheme::Custom`

The person's own gradient.

## `read`

The client theme in base64 settings, as READY's `user_settings_proto` or
a USER_SETTINGS_PROTO_UPDATE carries them. `None` when the settings don't
say, `Some(None)` when they say there's none.

## `read_standard`

The standard theme in base64 settings, as [`read`] takes them. `None`
when the settings carry no `appearance`.

## `write`

`appearance`, the message as the account keeps it, with the standard
theme set to `standard` and the client theme to `client`, or none: the
rest of it as it was, unknown fields too.

## `write_custom`

A `CustomUserThemeSettings`, with the fields protobuf leaves out at zero
left out.

## `custom_theme`

A `CustomUserThemeSettings`' gradient.
