# `profile_effect.rs`

Profile effects: the animation over a profile card that someone equips
from Discord's shop. A user's profile names the effect by SKU
(`profile_effect: {id, expires_at}`); the layers it plays come from the
shop's product, `GET /collectibles-products/{sku}`, whose item Discord's
client builds its `ProfileEffect` from. See
<https://docs.discord.food/resources/collectibles>.

## `Layer`

One picture of an effect: an APNG laid over the card at a place, shown from
a time for a duration, around again when it loops.

## `Layer::src`

The address of its picture.

## `Layer::start`

When it starts and how long it plays, in milliseconds after the effect
starts.

## `Layer::looped`

It plays again after `loop_delay` milliseconds, and again.

## `Layer::x`

Where its top left corner lies, in pixels from the card's.

## `Animation`

How Discord's client plays an effect: `animationType` 1 plays at rest
while the window has the focus and holds its reduced-motion picture
otherwise; 2 plays only while the window has the focus and shows nothing
otherwise; 0, or none, plays at all times.

## `Effect`

A profile effect, as the shop describes it.

## `Effect::animation`

When it plays.

## `Effect::sku`

The SKU it was sold as.

## `Effect::layers`

Its layers from the lowest up.

## `Effect::still`

The picture that shows while it doesn't play: Discord's
`reducedMotionSrc`, else its `staticFrameSrc`, else its thumbnail.

## `sku`

The effect a profile response names: the server's, else the user's own.

## `address`

An address the shop gives, which is whole or starts at the CDN's root.

## `parse`

The effect in a collectible product's answer: its first item that has
effects. An effect with `randomizedSources` plays one of them, the same
one in each layer, as the client does: `pick` chooses it.
