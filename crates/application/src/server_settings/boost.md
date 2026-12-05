# `boost.rs`

Boost Perks: the banner, the invite background and the boost progress
bar, each at the boost level that unlocks it, as Discord's client shows
them on that page and saves them with `PATCH /guilds/{id}`.

## `BoostPage`

Boost Perks, with its draft.

## `BoostPage::original`

What Discord has.

## `BoostPage::unlocked`

Whether the server's level unlocks a picture: an invite background
at level 1 (`INVITE_SPLASH`), a banner at 2 (`BANNER`).

## `BoostPage::animated`

Whether it may be animated: a banner at level 3
(`ANIMATED_BANNER`); an invite background never.

## `BoostPage::picture`

The banner or background as it would be saved: its address, a new
one's preview, or neither.

## `BoostPage::follow`

Takes what changed elsewhere, unless the draft changed it.

## `BoostPage::change`

What saving would change; none when nothing does.
