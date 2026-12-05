# `unread.rs`

Which channels have unread messages and mentions, kept the way Discord's
clients keep it: Discord stores only the last read message per channel,
and clients compare it with each channel's last message themselves.
See <https://docs.discord.food/topics/read-state>.

## `Read::last`

The last read message's snowflake.

## `Unreads::last_messages`

Each channel's newest message.

## `Unreads::joined`

When this account joined each server, as a snowflake. Channels it never
read count as read up to then, as in Discord's clients.

## `Unreads::settings`

Notification settings by server, [`PRIVATE`] for DMs; each shared
with the snapshots that publish it until Discord changes it.

This account's notification settings for a server, or with
[`PRIVATE`] its DMs; none until Discord sends them.

## `Unreads::default_levels`

Each server's default notification level, for accounts that kept it.

## `entries`

Discord sends some lists as `{"entries": [...]}` with versioning capabilities.

## `now`

Now, in Unix milliseconds, for whether a mute is still in force.

## `Unreads::learn_channel`

A channel object's newest message.

## `Unreads::learn_thread`

A thread's newest message, and with this account's thread member,
that it read the thread up to when it joined, as a thread it never
opened has no read state.

## `Unreads::joined_thread`

This account's thread member in `thread`: it read the thread up to
when it joined, unless it read further.

## `Unreads::learn_server`

A guild object's channels and threads, and its default
notification level.

## `Unreads::learn_own_member`

This account's member object in a server, for when it joined.

## `Unreads::learn_settings`

A server's settings, or with no server, those of DMs.

## `Unreads::next_mute_end`

The soonest end of a mute in force, in Unix milliseconds, when what
shows muted changes by itself.

## `Unreads::apply`

Applies a gateway event; returns whether unread state may have changed.
`roles` gives this account's roles by server, for role mentions.

## `Unreads::notifies`

Whether a new message should notify this account, following its notification
settings as Discord's clients do. A DM notifies unless it's muted. In a server,
the channel's level applies, else its category's, the account's for the server,
then the server's default: every message, mentions only, or nothing. Muting a
server, category or channel leaves only mentions. Only written messages notify:
people's messages and replies, and apps' answers to their commands, but not joins,
pins and the like. A thread's message follows `thread`'s own settings, else
those of `place`, its channel, and only mentions notify from one this account
isn't in; any other message's `place` is its channel. `category` is the
channel's.

## `Unreads::mentions_me`

Whether a guild message pings this account, respecting its settings.

## `Unreads::state`

Whether a channel has unread messages, and how many mention this account.

## `Unreads::last_read`

The snowflake of the last message this account read in a channel, or 0.

## `Unreads::opened`

Whether this account has a read state of its own in a channel: it
opened it, or for a thread, joined it.

## `Unreads::last_message`

A channel's newest message, or 0 when none is known.

## `Unreads::mark_read`

Marks a channel read up to its newest message. Returns that message's
id when this changed anything, for acknowledging it on Discord.

## `Unreads::mark_unread`

Marks a channel unread after `last`, with `mentions` of the messages
after it calling on this account, as Mark Unread does.

## `Unreads::suppressed`

Whether the notification settings keep @everyone and @here, and role
mentions, from calling on this account in a server.

## `Unreads::server_muted`

Whether a server is muted in the notification settings.

## `Unreads::channel`

A server's text channel's muted, unread and mention state, for an
account with `access` to it, as a snapshot marks it.

## `Unreads::private_marks`

Whether a DM is muted and unread, its mentions and the last message
read. A muted DM shows neither unread nor mentions, as in Discord.
