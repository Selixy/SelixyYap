# `profile.rs` (2)

## `BadgeLevel::kind`

The kind of badge ("Spielzeit"), when the level has a name of its own.

## `BadgeLevel::title`

The level's name ("Eisern"), or the badge's when it has no levels.

## `BadgeLevel::progress`

How far along they are ("1.816 Stunden gespielt").

## `BadgeLevel::picture`

The address of the large picture, an SVG.

## `with_levels`

Adds the levels from `GET /users/{id}/badges`, an answer of
`{"badges": [{name, info_label, current_tier, tiers, ...}]}`, to the
badges they belong to. Discord's client matches them by the picture of
the level, which both lists carry.

## `MutualServer`

A server this account shares with someone.

## `MutualServer::nick`

Their nickname there, when they set one.

## `MutualFriend`

A friend this account shares with someone.

## `MutualFriend::avatar`

The address of their avatar.

## `OwnProfile`

This account's own profile as Discord's profile editors change it, in
a server or its main one: what it set, and what shows where it set
nothing. An empty text or no picture goes by `fallback`, as Discord's
client shows them.

## `OwnProfile::name`

The server nickname, or the display name.

## `OwnProfile::avatar`

The addresses of the avatar and banner, when set.

## `OwnProfile::accent`

The main profile's banner colour.

## `OwnProfile::fallback`

In a server, its profile outside any server; outside, the username
and Discord's default avatar.

## `PICTURE_LIMIT`

The largest picture Discord's client uploads as an avatar or banner.

## `parse_server`

This account's profile in `guild`, from the profile endpoint's answer
for its own id with `guild_id`.

## `parse_main`

This account's main profile, from the profile endpoint's answer for its
own id without a server.

## `color`

A colour field that may be missing or null.

## `theme_colors`

A profile's theme: `theme_colors`, two colours as numbers.

## `text`

A text field that may be missing, null or empty.

## `parse`

A profile from the profile endpoint's answer. The server's profile, asked
for with `guild`, wins over the person's own where they set one.

## `tests::the_servers_profile_wins_over_their_own`

Her main profile: what she set, over her username and Discord's
default avatar.

## `Frame`

A profile frame, as the shop describes it.

## `Frame::layers`

Its pictures, the back ones first.

## `Frame::inner_width`

The item's `inner_width`: the card's width its pictures are drawn for,
always more than 0.

## `Frame::overflow_top`

The item's `overflow_top`, how far it reaches above the card, 0 when
it doesn't say.

## `Frame::overflow_bottom`

The item's `overflow_bottom`, how far it reaches below the card.

## `Frame::overflow_horizontal`

The item's `overflow_horizontal`, how far it reaches past each side.
