# round
### `round.rs`

A notification's picture cut in a circle, as Discord's client does before
it hands an avatar to the desktop: a square of the picture, clipped to its
inscribed circle with a smooth edge, and clear outside it.

#### `MAX_SIDE`

The largest side the picture is given at: the notification service scales
it down, and a high-density screen shows it at twice 128.

#### `Round`

A square RGBA picture, its sides in pixels.

#### `round`

The centre square of the `width` by `height` RGBA `pixels`, at most
[`MAX_SIDE`] wide, with its corners cleared by a circle. None when the
pixels don't fill the size said.

#### `sample`

The picture between its four nearest pixels at `at`, the colours weighed by
their opacity so that a clear pixel's hidden colour never leaks into its
neighbours; a clear result has no colour either.
