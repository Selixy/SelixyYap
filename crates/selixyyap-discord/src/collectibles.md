# `collectibles.rs`

What a person equips from Discord's shop, as it reaches SelixyYap on user
objects: an avatar decoration, drawn around their avatar, and a nameplate,
drawn behind their row in a member list and on their account card. Both
are pictures on the CDN's media path, named by the SKU they were sold as.

## `PALETTES`

A nameplate's palette: what Discord's client calls `darkBackground` and
`lightBackground`, which it tints the plate's gradient with on a dark theme
and on a light one. A palette Discord adds later, or a custom one, has no
colour here.

## `Plate`

A nameplate someone equips, as [`crate::message::Names`] keeps it.

## `Plate::sku`

The SKU it was sold as, which names its pictures.

## `Plate::palette`

Its palette, as an index into [`PALETTES`]; none for one SelixyYap
doesn't know, whose plate shows its picture without the colour.

## `Plate::parse`

Reads `collectibles.nameplate`, when it has a SKU. A palette SelixyYap
doesn't know, such as a custom one, leaves the plate without a colour.

## `Plate::restore`

A plate saved by [`Self::palette_name`].

## `Plate::palette_name`

The palette's name, as Discord sends it; empty without one.

## `Plate::shown`

The plate as a member list or card shows it, with the address of its
picture.

## `Style`

Display name styles Discord's client draws a name with: a font, an effect
and up to five colours. Most people have none, so [`crate::message::Names`]
keeps them in a map of those who do, at 24 bytes each.

## `Style::font`

Discord's `font_id`: 11 is the usual font, the rest are Sakura (3),
Jellybean (4), Modern (6), Medieval (7), 8Bit (8), Vampyre (10),
Tempo (12), Monkey Bars (13), Mainframe (14), Headbang (15) and
Journal (16).

## `Style::effect`

Discord's `effect_id`: solid 1, gradient 2, neon 3, toon 4, pop 5, glow
6, prism 7, gummy 8.

## `Style::parse`

Reads `display_name_styles`: `{font_id, effect_id, colors}`, the
colours as integers.

## `Style::colors`

The colours it asks for, as RGB.

## `Nameplate`

A nameplate ready to show.

## `Nameplate::picture`

The address of its still picture: a strip that fills the row's right
end, behind the name.

## `Nameplate::colors`

The RGB colours its gradient takes from its palette, on a dark theme
and on a light one; none for a palette SelixyYap doesn't know, which
leaves the picture bare.

## `decoration_sku`

The SKU of an avatar decoration, from `avatar_decoration_data`.

## `picture`

The address of a collectible's still picture, which Discord's client
shows unless the person hovers it: the decoration around an avatar, or
the strip of a nameplate. The animated one is `/animated`, an APNG,
or `/video`, a WebM.
