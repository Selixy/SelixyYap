# `dominant_colour.rs`

The colour that stands out most in a picture, which a profile without a
banner, accent or theme tints its banner with, as Discord does. No
toolkit in it: the window gives it pictures in either byte order.

## `Order`

The order of a pixel's bytes.

## `Order::Bgra`

tiny-skia's, which the window keeps pictures in on the CPU.

## `dominant`

The colour that stands out most in `pixels`, four bytes each, as
0xRRGGBB: the average of its opaque pixels, each counted by how
saturated it is, so a vivid avatar on a grey background gives its vivid
colour. A grey picture gives its plain average. None for a picture with
no opaque pixel.
