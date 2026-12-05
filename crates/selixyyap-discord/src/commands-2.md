# `commands.rs` (2)

## `Place::guild`

The server; none in a DM or group DM.

## `Place::parent`

A thread's channel, whose command permissions the thread takes.

## `Place::recipient`

In a one-to-one DM, the other person: the DM is the
[`Context::BotDm`] of their app's commands.

## `Place::permissions`

This account's permissions in the channel; [`permission::ALL`] for
an owner or administrator. Not read outside a server.

## `Place::roles`

This account's roles in the server.

## `Place::nsfw`

Age-restricted commands are offered here: the account may see
age-restricted content, and the channel or server is age-restricted,
or in a DM its settings offer them.

## `CommandIndex::parse`

An index as `GET .../application-command-index` gives it, with
`user_installed` for `/users/@me`'s. A command or app SelixyYap can't
read is left out.

## `CommandIndex::merged`

This account's own index, `self`, with a place's, in the place's
order and then the account's: Discord's client takes a command in
both from the account's, and its app from the place's, which says
who may use it there. Each is shared.

## `CommandIndex::usable`

The commands this account may use at `place`, in the index's
order, as Discord's client decides; see [`Self::may_use`].

## `CommandIndex::may_use`

Whether this account may use `command` at `place`, step by step as
Discord's client: where it may be used, whether it's age-restricted,
then in a server, unless an administrator or it's installed for the
account, the permissions to use commands and send there, the
command's and then its app's overrides for the channel, the
command's for the member, its app's for the member, which can only
refuse, then `default_member_permissions`.

## `channel_rule`

What a command's or app's permissions say of `place`'s channel: its own
(a thread its channel's), else all channels'.

## `member_rule`

What a command's or app's permissions say of this account: its own
override, else any of its roles allowed, else any denied, else
@everyone's.

## `Owner`

Whose index: a server's, a DM's or group DM's, or this account's own.

## `Owner::resource`

The resource the index is under, as `GET /{this}/application-command-index`
takes it.

## `Stale`

Which kept indexes are out of date, as Discord's client counts them.

## `Stale::All`

A new gateway session (READY): every one.

## `Stale::Guild`

GUILD_APPLICATION_COMMAND_INDEX_UPDATE: a server's, now at
`version`, and the DMs with its apps' bots.

## `Stale::User`

USER_APPLICATION_UPDATE or USER_APPLICATION_REMOVE: this account's own.

## `Kept`

The indexes fetched, until Discord's client would count them out of
date. Shared by the clones of [`crate::service::Discord`].

## `Slot`

An index kept, or being fetched, and what's known of it.

## `Slot::bot`

For a DM's, the bot it's with.

## `Slot::bots`

For a server's, its apps' bots, whose DMs' indexes go out of date
with it.

## `Slot::version`

The kept index's version.

## `Slot::failed`

When it last couldn't be had.

## `Slot::index`

The index, locked while it's fetched, so one index is fetched once
however many ask, while others' go on.

## `Kept::watching`

Keeps indexes, marking them out of date as the gateway says.

## `Kept::mark`

Marks the indexes `stale` names out of date, for the next use to
fetch again.

## `Kept::get`

`owner`'s index, kept or fetched with `fetch`, given its
[`Owner::resource`], which gives None while Discord is still building
it. `bot` is the bot a DM's is with. One out of date that can't be
fetched again is still given.

## `Kept::slot`

The slot of `owner`'s index, made if there's none, and now the one
used last.
