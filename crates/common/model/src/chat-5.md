# `chat.rs` (5)

## `ServerFolder`

A folder of servers on the rail, as Discord's server list keeps them.

## `ServerFolder::id`

Unique across networks, such as `discord-folder:7`.

## `ServerFolder::name`

Its name; none when it has none, and the rail names it by its servers.

## `ServerFolder::color`

Its colour as RGB; none for the default.

## `ServerListEntry`

One entry of the rail's server list: a folder with its servers, or with
no `folder` one server outside any.

## `ServerListEntry::servers`

Its servers' ids, in order.

## `Role`

A room's standing from its power levels: admin is 100 and moderator 50.

## `ServerTag`

The server tag a Discord user wears beside their name: a few letters
from a server they represent, with that server's badge.

## `ServerTag::badge`

The address of the badge's picture; see [`DiscordCommand::Pictures`].

## `ServerTag::guild`

The Discord server it's from, by its guild id, whose card it opens;
none when that isn't known.

## `Nameplate`

A nameplate someone equips from Discord's shop: a strip of picture behind
their row in a member list or their account card, in a palette's colour.

## `Nameplate::picture`

The address of its picture; see [`DiscordCommand::Pictures`].

## `Nameplate::colors`

The RGB colours its gradient takes from its palette, on a dark theme
and on a light one; none leaves the picture bare.

## `NameStyle`

A Discord display name style: how someone's name is drawn, with up to
five colours. See `selixyyap_discord::collectibles::Style` for the ids.

## `NameStyle::new`

A style with up to five of `colors`.

## `NameStyle::colors`

The RGB colours it asks for.

## `EffectLayer`

One layer of a profile effect: an animated picture laid over a profile
card at a place, shown from a time for a duration, and again after a delay
when it loops. Times are milliseconds after the card opens.

## `EffectLayer::src`

The address of its picture; see [`DiscordCommand::Pictures`].

## `EffectAnimation`

When a profile effect plays, as Discord's `animationType` says.

## `EffectAnimation::Unspecified`

At all times.

## `EffectAnimation::Persistent`

At rest while pictures play; its still picture otherwise.

## `EffectAnimation::Intermittent`

While pictures play; nothing otherwise.

## `ProfileEffect`

A Discord profile effect, which plays over a profile card.

## `ProfileEffect::animation`

When it plays.

## `ProfileEffect::sku`

The SKU a profile names it by.

## `ProfileEffect::still`

The picture that shows while it doesn't play.

## `ProfileEffect::layers`

Its layers, the lowest first.

## `ProfileEffect::pictures`

The addresses of its pictures.

## `is_frame_layer`

Whether a picture is a layer of a profile frame,
`/collectibles-shop/{sku}/{id}/static`, where a decoration's or
nameplate's still is `/collectibles-shop/{sku}/static`.

## `moving_picture`

The address of a banner's or an avatar's moving version: Discord's moving
pictures have hashes that start with `a_`, and come as GIFs. Banners are
asked for as PNGs and avatars as WebPs.

## `moving_twin`

The moving twin of a picture on screen, whether a decoration's or
nameplate's `/animated` or an avatar's or banner's GIF: what stays with
it while pictures are let go.

## `EFFECT_PICTURE`

Marks the address of a profile effect's picture, which decodes at the
card's size rather than an avatar's.

## `Profile`

A person's profile, as their profile card shows it. The member list gives
what it knows; Discord adds the rest.

## `Profile::id`

Their Discord user id, as in [`ChatMember::id`].

## `Profile::handle`

Their Discord username.

## `Profile::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `Profile::decoration`

The address of the decoration they wear around it.

## `Profile::style`

How they draw their name.

## `Profile::effect`

The SKU of the profile effect they equip, which
[`Event::ProfileEffect`] describes.

## `Profile::frame`

The layers of the frame around their card, the back ones first; none
without one, or until [`Event::ProfileFrame`] says what it is.

## `Profile::theme`

The two colours of their profile's theme, when they set one.

## `Profile::premium_type`

Their Nitro type (`premium_type`): Nitro itself, 2, lets a profile have
a theme, the avatar's colours when it sets none; Basic (3) and Classic (1) do not.

## `Profile::private`

Their Discord profile is private: it hides some of what it holds
from those who aren't their friends.

## `Profile::banner`

The address of their banner, and its colour when there's no picture.
