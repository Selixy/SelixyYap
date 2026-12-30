# `service.rs`

SelixyYap's Discord connection: one gateway session kept open while SelixyYap runs.
It tracks the account's servers, their channels and who is in voice,
passes on live message events, and hands the voice server details for a
join to the voice worker.

## `Status::Offline`

Disconnected, with a reason a person can act on.

## `Status::SignedOut`

Discord closed the gateway with 4004 (authentication failed): it no longer
accepts the saved login. The session stops for good, like Discord's own
client, which then signs out and shows its login page.

## `VoiceMember::avatar`

The address of the avatar Discord shows for them on this server.

## `VoiceMember::muted`

Muted or deafened, by themselves or by the server.

## `VoiceMember::server_muted`

Muted or deafened by the server, which a moderator chose, and
Discord's client shows in red.

## `VoiceMember::streaming`

Sharing their screen with Go Live.

## `VoiceMember::video`

Their camera is on.

## `VoiceMember::elsewhere`

This account, in the call on another client, such as Discord's app
on a phone, rather than on this gateway session.

## `Account`

The linked account, as Discord shows it outside any server.

## `Account::username`

Its username, such as `derfayberr`, which the account card shows
under the pointer; empty while unknown.

## `Account::avatar`

The address of its avatar.

## `Account::decoration`

The decoration it wears around its avatar, and its nameplate.

## `Account::premium_type`

Its Nitro: 0 none, 1 Nitro Classic, 2 Nitro, 3 Nitro Basic; see
[`crate::api::upload_limit`].

## `Account::mfa_enabled`

It has two-factor authentication on, which a server owner needs to
change whether moderators do.

## `Account::has_email`

It has an email address, to which Discord sends the code that gives
a server away when two-factor authentication is off; only whether,
not the address.

## `Account::nsfw_allowed`

Discord lets it see age-restricted content, as its `nsfw_allowed`
says: an adult's, by the birthday it gave. Apps' age-restricted
commands are offered to no other.

## `Account::nsfw_commands_in_dms`

Its settings offer apps' age-restricted commands in DMs.

## `Account::client_theme`

The client theme its settings choose, a gradient Nitro gives.

## `Account::standard_theme`

The standard theme its settings choose.

## `Conversation`

A DM or group DM, as the DM list shows it.

## `Conversation::avatar`

The other person's avatar in a DM, or a group DM's icon.

## `Conversation::decoration`

The decoration the other person in a DM wears around their avatar.

## `Conversation::nameplate`

The nameplate the other person in a DM equips.

## `Conversation::style`

The display name style of the other person in a DM.

## `Conversation::tag`

The server tag the other person in a DM wears by their name.

## `Conversation::official`

The other person is Discord's own account, which is marked as official.

## `Conversation::empty`

A one-to-one DM nobody has written in yet, where the DM list offers to
wave.

## `Conversation::people`

Everyone in it, this account included.

## `Conversation::owner`

Who made a group DM; its member list crowns them.

## `Conversation::request`

A message request, waiting to be accepted or ignored. Requests count
no mentions, and spam isn't unread either.

## `Conversation::spam`

A request Discord thinks is spam.

## `Conversation::person`

The other person in a DM; none in a group.

## `Conversation::mentions`

Unread messages, as every message in a DM counts as a mention.

## `Conversation::last_read`

The snowflake of the last message this account read here, or 0.

## `Conversation::muted`

Muted in this account's notification settings, for now or for good.

## `Conversation::call`

A call is going on here. Who is in it is in [`Snapshot::voice`].

## `Conversation::ringing`

Whom Discord is ringing for the call, this account perhaps among them.

## `Conversation::presence`

A one-to-one DM's other person: whether they're around, when Discord
says so of a friend, and their custom status or what they're doing.
Not saved, since it's stale by the next start.

## `Conversation::preview`

A message request's latest message, as the requests list shows it.

## `Conversation::last_activity`

When its newest message came, or the DM opened, in Unix milliseconds:
what the DM list orders by, beside other networks' conversations.

## `Preview`

A message request's latest message, in short.

## `Preview::id`

Its snowflake, which says when it came.

## `Preview::text`

Discord Markdown, its mentions as names.

## `Preview::files`

How many files it carries, said when it has no text.

## `FriendRequest`

A friend request, sent to this account or by it.
