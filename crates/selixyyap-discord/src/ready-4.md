# `ready.rs` (4)

## `Overwrite`

A channel's change to the permissions of one role or member.

## `Server::put_event`

Keeps `event` as a GUILD_SCHEDULED_EVENT_CREATE or _UPDATE gives it, or
forgets it for a delete or one that no longer counts.

## `Server::readers`

Who can read `channel`, as Discord's id for its member list, which
channels with the same readers share: `everyone` when @everyone sees
it and no overwrite hides it, else a hash of the overwrites that allow
or deny seeing it. Discord's client works it out the same way.

## `Server::access`

Whether `user`, holding `roles`, can see `channel` and connect to it,
or send in it for a text channel. Computed as Discord does: the roles'
permissions, then the channel's overwrites for @everyone, for the roles,
and for the member.

## `Server::private`

Whether @everyone is kept out of `channel`, which Discord's client
marks with a lock on its icon: the channel's own overwrite for
@everyone denies viewing it, or for a voice or stage channel,
@everyone may not connect to it. Other roles may still be let in.

## `Server::may_send`

Whether `user`, holding `roles`, may send in `channel`'s text. A voice
channel's chat asks this apart from [`Self::access`], which is about
connecting to it.

## `Server::slowed`

Whether `user`, holding `roles`, waits out `channel`'s slowmode
between messages, as those who may bypass it don't.

## `Server::forwards_from`

Whether `user`, holding `roles`, may forward `channel`'s messages, as
Discord's client allows: the server lets its messages be forwarded,
and they may read the channel's history. Without the server's roles,
only the first is known.

## `Server::deletes`

Whose messages `user`, holding `roles`, may delete in `channel`, as
Discord's client decides: anyone's with Manage Messages, and none in
an archived thread that's locked, or that they couldn't open again
by sending in it. Without the server's roles, their own.

## `Server::put_channel`

Adds or replaces a channel or thread from a channel object.

## `Server::add_channel`

Adds a channel or category from a channel object, where the lists
end: one not known yet, for [`Self::sort_channels`] to place.

## `Server::place`

Puts channels and categories where `placements` say, as the
CHANNEL_UPDATE for each would, and gives where they were.

## `Server::remove_channel`

Removes a deleted channel, category or thread, and a channel's
threads.

## `Server::forget`

Takes a channel or category out of the lists, leaving its threads.

## `Server::put_thread`

Adds or replaces a thread from a channel object. One without
this account's thread member keeps whether it's in it, as
THREAD_UPDATE leaves the member out.

## `Server::thread_mut`

A known thread, to change.

## `Server::channel`

A text or voice channel, or a thread, by id.

## `Server::parent`

The channel a thread is in.

## `Server::category`

The channel's category, if it has one this server still lists; a
thread's is its channel's.

## `Server::category_order`

Where a channel's category comes in Discord's order: channels outside
categories first, then each category by position.

## `Server::sort_channels`

Discord's order: by category, then by position.

## `Server::order`

Where each of `channels` was, in Discord's order: the keys borrow
their ids, as [`Self::category_order`]'s copies would cost a large
server two allocations a channel on each sort.

## `Server::channel_name`

A text or voice channel's name, or a thread's.

## `Server::server_permissions`

What `user`, holding `roles`, may do in the server as a whole: the
@everyone role's permissions and their roles'. The owner and
administrators may do everything.

## `Server::role_permissions`

What `user`'s roles give them, before a timeout takes it away.

## `Server::channel_permissions`

What `user`, holding `roles`, may do in `channel`, computed as Discord
does: [`Self::server_permissions`], then the channel's overwrites for
@everyone, for the roles, and for the member.
A thread takes its channel's overwrites.

## `Server::category_permissions`

What `user`, holding `roles`, may do in a category, as
[`Self::channel_permissions`] works it out for a channel; none for
one the server doesn't have.

## `Server::overwritten`

[`Self::server_permissions`] with a channel's or category's
overwrites applied: @everyone's, the roles', then the member's.
Channel Permissions asks it of a draft's overwrites too.

## `Server::timed_out`

`permissions` as a timeout of `user`'s leaves them: viewing channels
and reading their history, unless the owner or an administrator,
as Discord's client works it out after the overwrites.

## `Server::top_position`

The position of the highest of `roles`, which decides whom a member
outranks; 0, @everyone's, with none.

## `Server::outranks`

Whether `me`, holding `my_roles`, outranks `target`, holding
`target_roles`, as Discord requires before kicking, banning, timing
out, renaming or changing the roles of someone: nobody outranks the
owner, the owner outranks everyone else, and otherwise the highest
role must be higher. Nobody outranks themselves; their own nickname
takes [`permission::CHANGE_NICKNAME`] instead.

## `Server::may_grant`

Whether `me`, holding `my_roles`, may give `role` to someone or take
it away: it takes [`permission::MANAGE_ROLES`] and a highest role
above it, unless `me` owns the server. Nobody grants @everyone, a
role an integration manages, or one the server doesn't have.

## `bits`

Discord sends permission bits as decimal strings.

## `role`

A role object as its id and permission bits.

## `Server::put_role`

Adds or replaces a role from a role object.

## `Server::remove_role`

Removes a deleted role.

## `Server::may_mention_everyone`

Whether `user`, holding `roles`, may mention @everyone, @here and every role
in `channel`.
