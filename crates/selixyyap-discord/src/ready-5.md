# `ready.rs` (5)

## `Server::mentionable`

The roles a message in a channel may mention, highest first, with their ids and
colours: every named role with `everyone`, else those anyone may mention.

## `Server::named_roles`

A member's named roles, highest first, each with its colour if it has one.

## `Server::role_icon`

The picture of a member's highest role that has one, as Discord draws
it by their name.

## `Server::group_role_icon`

The picture beside a role's group in a member list, while the server
may have role icons.

## `Server::color`

The colour Discord gives a member's name: their highest coloured role's.

## `auth_token`

The login Discord refreshed this one to, which takes the place of the
one SelixyYap identified with from now on. The web client's capabilities,
which SelixyYap sends, ask for it.

## `servers`

Servers from READY's guilds, in READY's order; the service orders them as
the account's settings say.

## `server`

One guild object, from READY or GUILD_CREATE.

## `permute`

Reorders `list` to hold what was at each of `order` in turn, as
`sort_by_cached_key` applies its sorted indices.

## `is_thread`

Whether a channel object is a thread.

## `overwrites`

A channel object's permission overwrites.

## `parse_thread`

A thread from its channel object, with this account's thread member
when it carries one; none for anything but a thread.

## `display_name`

The name Discord shows for a user object: their display name, else their
username.

## `cdn`

Discord's CDN, or the test server.

## `media`

Discord's media proxy, or the test server.

## `STICKER_LOTTIE`

Discord's sticker formats besides PNG and APNG: a Lottie animation, which
is JSON, and a GIF.

## `sticker`

A sticker's picture at the size Discord shows it in a message. Animated
GIF stickers come from the media proxy; Lottie stickers are JSON from the
CDN.

## `is_sticker`

Whether `url` is a sticker's, of any size, as [`sticker`] and
[`sticker_at`] make them: Discord's CDN's or its media proxy's.

## `sticker_at`

A sticker's picture at `size` pixels: the message shows it at 160, and
the picker's tiles at [`crate::stickers::TILE_SIZE`].

## `lottie_sticker`

Whether `url` is a Lottie sticker's, as [`sticker`] makes them: the only
pictures that decode as Lottie.

## `custom_emoji`

A custom emoji's picture, at `size` pixels at most.

## `offered_tag`

The tag a server offers its members, from its `profile`, which a user
account's READY puts under its `properties`.

## `guild_tag_badge`

The badge of a server's tag, which people wearing it show by their name.
Shown at 14px; this is sharp at twice that.

## `badge_icon`

The picture of a profile badge, such as HypeSquad Bravery, by the icon
hash its profile gives.

## `is_asset_svg`

Whether an address is one of Discord's own SVG assets, as the large pictures
of its badges are. Nothing anyone uploads is served from there.

## `avatar`

A user's avatar. Without one, Discord shows one of its default avatars,
picked from the account's id.

## `role_icon`

A role's picture, at twice the size a member list draws it.

## `banner`

A profile or server banner, at the profile card's widest.

## `splash`

A server's invite background, at the width its settings show it.

## `application_icon`

An application's icon, as authorizing it shows it.

## `member_banner`

The banner a member set for one server.

## `member_avatar`

The avatar a member set for one server, which Discord shows there instead.

## `murmur3`

MurmurHash3's 32-bit hash with seed 0, which Discord's client hashes
member list ids with.

## `tests::server_permissions_and_the_role_hierarchy`

A member acts on those below their highest role, never the owner
or themselves; the owner acts on everyone else.
