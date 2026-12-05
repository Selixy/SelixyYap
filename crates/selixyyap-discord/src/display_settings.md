# `display_settings.rs`

The account's display settings, as Discord's user settings keep them: the
UI density and the time format in `appearance`, and in `text_and_images`
how messages show and when pictures move.
SelixyYap reads these fields and writes only them, each of the two
messages whole, since Discord resets what a write of a message leaves out.

## `TEXT_AND_IMAGES`

`PreloadedUserSettings.text_and_images` and `.appearance`.

## `UI_DENSITY`

`AppearanceSettings.ui_density` and `.timestamp_hour_cycle`, enums.

## `VIEW_IMAGE_DESCRIPTIONS`

`TextAndImagesSettings`' fields: `BoolValue`s, and `animate_stickers`, a
`UInt32Value`.

## `Display`

What the settings say of how things show; `None` where they leave the
default, which each field's reader knows.

## `Display::ui_density`

1 compact, 2 cozy, 3 responsive, 4 default.

## `Display::hour_cycle`

0 automatic, 1 twelve-hour, 2 twenty-four-hour.

## `Display::animate_stickers`

0 always, 1 on interaction, 2 never.

## `Display::merged`

These with what `update` says over them.

## `Edit`

One change to the display settings.

## `Part`

The message of the settings a change goes to.

## `Edit::shown`

These settings as this change leaves them.

## `Edit::field`

The field it sets and what goes in it.

## `Value`

What a field holds: a bare enum, which a zero leaves out, or a
`BoolValue` or `UInt32Value`, which holds its number unless it's zero.

## `part`

A message of the settings, in base64 as READY or an update carries them,
as it holds it: what a change to it starts from.

## `read`

What the settings say of the display; what they leave out stays `None`.

## `write`

`current`, a message of the settings, with `edit` made, the rest as it
was, unknown fields too.

## `encode`

Base64 settings holding `part` alone, as a PATCH sends them.
