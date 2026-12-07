# `profile.rs`

A person's Discord profile: who they are across Discord, and in one
server. See <https://docs.discord.food/resources/user#get-user-profile>.

## `Profile::name`

Their nickname in the server, else their display name or username.

## `Profile::avatar`

The address of their avatar: the server's, else their own.

## `Profile::banner`

The address of their banner: the server's, else their own.

## `Profile::accent`

The banner's colour when they have no banner picture.

## `Profile::bio`

Their "About me", in Discord Markdown.

## `Profile::roles`

Their roles' ids in the server.

## `Profile::joined`

When they joined the server, in Unix milliseconds.

## `Profile::created`

When their account was made, in Unix milliseconds.

## `Profile::mutual_servers`

The servers this account shares with them.

## `Profile::mutual_friends`

The friends this account shares with them, by username
(`mutual_friends.rs`).

## `Profile::tag`

The server tag they wear by their name.

## `Profile::badges`

The badges their profile shows, in Discord's order.

## `Profile::effect`

The SKU of the profile effect they equip, which
[`crate::service::Discord::profile_effect`] describes.

## `Profile::theme`

The two colours of their profile's theme, a Nitro setting: the card's
gradient runs from the first to the second.

## `Profile::premium_type`

Their Nitro (`premium_type`): 2 and over lets a profile wear a theme,
which the client takes from the avatar when none is set.

## `Profile::private`

Their profile is private: Discord hides some of it from non-friends.

## `Profile::connections`

The accounts on other services their profile shows.

## `Profile::widgets`

The widgets on their board, whose games only
[`Discord::name_widgets`](crate::service::Discord::name_widgets) names.

## `Profile::wishlist`

Where their wishlist is, if they have one that's said.

## `Profile::frame`

The SKU of the profile frame they equip, which
[`crate::service::Discord::profile_frame`] gives.

## `FrameLayer`

One picture of a profile frame, as the shop describes it.

## `FrameLayer::src`

The address of its still picture, the only one the client draws.

## `FrameLayer::kind`

`staple`, once past an end; `rail`, the card's height; `border`,
repeated down it.

## `FrameLayer::anchor`

`top`, `bottom` or `center`.

## `FrameLayer::front`

It goes over the card, not behind it.

## `frame_sku`

The SKU of the profile frame a profile's person equips: the item of
`collectibles` that is a frame, in the server's profile before their own.

## `frame`

The profile frame a shop product holds: its item's `layers`, `{id, type,
order, anchor}`, each a still at `/media/v1/collectibles-shop/{sku}/{id}/static`,
the back ones first, and its measures. None for a product without layers
or without `inner_width`.

## `RecentEntry`

A past thing on someone's Activity tab.

## `RecentEntry::picture`

The address of its picture.

## `RecentEntry::music`

It's music, marked with a note.

## `RecentEntry::at`

When it ended, in milliseconds.

## `recent_entries`

What's in someone's outbox that this shows: music, what they watched and
games they played, by the client's numbers for `content_type`.
A game keeps the icon of its application, found when the picture is asked.

## `Connection`

An account on another service that a profile shows, such as Steam.

## `Connection::kind`

The service, as Discord names it: `steam`, `twitch`, `github`.

## `Connection::url`

Where the account is, when Discord's client knows how to link it.

## `Connection::since`

When the account was made, in Unix milliseconds, when the service says.

## `connection_url`

A connected account's page on its service, where Discord's client links
one.

## `Badge`

One of the badges a profile shows: HypeSquad, Active Developer, a
subscriber's Nitro tier and the like.

## `Badge::description`

What it says on hover, such as "HypeSquad Bravery".

## `Badge::icon`

The address of its picture.

## `Badge::link`

Where Discord's client sends a click on it, when it does.

## `Badge::level_icon`

The address of the picture Discord's profile gives it for its level,
the key to its details in [`with_levels`].

## `Badge::level`

What its tooltip says beyond the description, once [`with_levels`]
has found it: only the badges that level up have any.

## `BadgeLevel`

What Discord's tooltip shows for a badge that levels up, such as playing
time: its kind above, its level in capitals, how far along the person is,
and a large picture of the level.
