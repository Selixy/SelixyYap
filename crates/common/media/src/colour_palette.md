# `colour_palette.rs`

The colours Discord's client takes from an avatar for a Nitro profile
with no theme colours of its own: the first two of the palette its
`quantize` (modified median cut, as colour-thief runs it) makes of the
avatar's pixels, five colours from every tenth pixel, leaving out
see-through ones and near white.

## `palette`

The palette of up to `count` colours of `pixels` (four bytes each), the
biggest first, as 0xRRGGBB.
