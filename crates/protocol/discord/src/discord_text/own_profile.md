# `own_profile.rs`

This account's own profile, in a Discord server or its main one:
fetching it for its editor, reading a picture chosen for it as Discord's
client sends one, and saving it. See "Editing one's profile" in
docs/discord/people.md.

## `AVATAR`

The size Discord's client crops a picture to before it sends it: a
square avatar, and a banner 17 by 6. One smaller goes at its own size.

## `AVATAR_PREVIEW`

The preview's size: as the editor's card gets everyone's pictures, a
128px avatar for its 120px one, and a banner 600 wide.

## `command`

Carries out a command about this account's own profile, or gives back
any other.

## `asked_widget`

A widget as the service names it.

## `named_widget`

A widget with the names the service found, and the comments it was asked with.

## `wishlist_refusal`

What Discord refusing a wishlist means: it's hidden from this account when
it's forbidden or said not to exist, as a private one is to anyone else.

## `guild`

The Discord server a profile is in, by its server id: `Some(None)` for
the main profile, and none for an id that isn't a server's.

## `own_profile`

The profile as SelixyYap shows it, its fallback's bio's mentions written
as names.

## `picture`

A picture as Discord's client sends it: a data URI, or null to go by
the fallback's.

## `server_bodies`

What Discord's client sends for a change in a server: the member's
fields, its nickname and avatar, for `PATCH /guilds/{id}/members/@me`,
and the profile's, its banner, bio and pronouns, for `PATCH
/guilds/{id}/profile/@me`. An empty text goes by the main profile's.

## `main_bodies`

What Discord's client sends for a change to the main profile: the
user's fields, its display name and avatar, for `PATCH /users/@me`, and
the profile's, its bio, pronouns, banner and banner colour, for `PATCH
/users/@me/profile`. An empty display name goes by the username. The
server tag is neither's: Discord's editor sends it to `PUT
/users/@me/clan`; see `Discord::save_main_profile`.

## `read_picture`

The picture at `path` as Discord's client sends it for a profile: cropped
from its middle to a square avatar or a 17 by 6 banner, at most
[`AVATAR`] or [`BANNER`], with a preview at the editor's size. Only the
file to send and the preview stay; the decoded picture goes. An animated
GIF goes as it is, so it stays animated.

## `read_shaped`

The picture at `path` as Discord's client sends it: cropped from its
middle to the shape of `largest`, and at most that, with a preview of
`preview`'s size. `what` names it in an error, such as "a profile
picture".

## `crop`

The middle of `picture` in the shape of `largest`, shrunk to it if it's
larger.

## `tests::saved`

A `width` by `height` picture saved as `format` in a new directory.

## `tests::a_server_tag_stays_out_of_the_user_and_profile_bodies`

Discord's editor sends the tag to its own endpoint: `primary_guild_id`
in `PATCH /users/@me` isn't what its Save does.
