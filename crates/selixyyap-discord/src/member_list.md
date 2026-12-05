# `member_list.rs`

A channel's member list, as Discord's sidebar shows it: the people who can
read the channel, under their highest hoisted role, then online, then
offline. Discord sends the rows a client subscribed to in
GUILD_MEMBER_LIST_UPDATE events, and keeps them current with operations
on those rows.

## `ROWS`

The rows SelixyYap asks for, group headings included.

## `ListedMember`

One person in the list, ready to show.

## `ListedMember::bot`

An application's account.

## `ListedMember::avatar`

The address of the avatar Discord shows for them on this server.

## `ListedMember::decoration`

The decoration they wear around their avatar, and the nameplate
behind their row.

## `ListedMember::style`

How they draw their name, when they have a display name style.

## `ListedMember::group`

The heading they're listed under, with its size, such as `Mods — 2`.

## `ListedMember::group_icon`

The address of the picture of the role their group is, and of the
highest of their roles that has one.

## `ListedMember::tag`

The server tag they wear by their name.

## `ListedMember::color`

The RGB colour of their highest coloured role.

## `ListedMember::activity`

Their custom status, else what they're doing, as Discord shows it.

## `ListedMember::activities`

What they're doing, in full, as their profile shows it.

## `ListedMember::roles`

Their roles' ids, shared with [`Names`]; empty outside a server.

## `ListedMember::timed_out_until`

When their timeout ends, in Unix milliseconds, while they're timed
out as far as SelixyYap knows.

## `ListedMember::boosting_since`

Since when they've boosted the server, in Unix milliseconds, while
they do, as Discord's member list marks them.

## `Presence`

Whether someone is around, as their status dot shows.

## `Presence::Mobile`

Online, and only on a phone.

## `Presence::Offline`

Offline or invisible.

## `Presence::parse`

Reads a presence object: its status, and from `client_status` whether
they're online only on a phone, which Discord marks with a phone.

## `Person`

What the list says about one member besides their name.

## `Person::roles`

Shared with [`Names`] while it knows them.

## `Person::activities`

Not saved: a game is over by the next start, and the line above
says enough until Discord sends the presence again.

## `Row::Unknown`

A row Discord hasn't sent.

## `MemberList::channel`

The channel it shows for, of those sharing it.

## `MemberList::readers`

Who can read its channels, as Discord's id for the list; see
[`Server::readers`]. Channels with the same readers share a list.

## `MemberList::heard`

When Discord last sent anything for it; not saved, so a saved list
is asked for again.

## `MemberList::synced`

Whether Discord has sent the list yet.

Whether Discord has sent the list yet.

## `MemberList::counts`

Each group's size, which may exceed the rows SelixyYap asked for.

## `MemberList::count`

How many people can read the channel.

How many people can read the channel, once Discord has said.

## `MemberList::people`

The listed members' roles and presence, by user id.

## `MemberList::show_for`

Shows the list for another channel with the same readers.

## `MemberList::heard_within`

Whether Discord sent anything for it within `within`.

## `MemberList::stale_at`

When it stops being fresh after `within`.

## `MemberList::lists`

Whether it lists `user`.

## `MemberList::apply`

Applies one GUILD_MEMBER_LIST_UPDATE, learning the members it carries.
Returns whether this list changed. Updates to other lists, such as the
one of a channel shown before, are left out.

## `MemberList::presence`

Applies a PRESENCE_UPDATE to a listed member; returns whether it changed.

## `MemberList::members`

The members in the rows SelixyYap has, in Discord's order.

## `row`

One row from an item: a group heading, or a member, whose name, roles and
presence it learns.

## `activity`

What Discord shows under a member's name: their custom status, else what
they're playing, streaming, listening to, watching or competing in. A
custom emoji starts the status in Discord's markup, `<:name:id>`; see
[`status_emoji`].

## `status_emoji`

The custom emoji an [`activity`] starts with, and the words after it.
