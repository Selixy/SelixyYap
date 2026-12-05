# `service.rs` (3)

## `Snapshot::soundboard_volume`

The soundboard's volume, from 0 to 100 on the power curve of the
other volumes, and the sounds that play as this account joins
voice, as its settings keep them; the volume is none until they say,
which is [`soundboard::DEFAULT_VOLUME`].

## `Snapshot::afk_timeout`

How long, in seconds, nobody uses a client before it's away, as the
settings keep it.

## `Snapshot::stream_previews_disabled`

Whether the account's settings leave out the previews of its
streams.

## `Snapshot::friend_requests`

Friend requests waiting for an answer: those sent to this account
first, then those it sent, the newest first in each.

## `Snapshot::voice`

Who is in each voice channel, by channel id and then by name.

## `Snapshot::voice_started`

When each busy server voice channel's session started, in Unix
seconds, by channel id, as Discord says: the time its first person
joined, which a channel's row counts from.

## `Snapshot::listed`

The channel whose member list is on screen, and how many people can
read it.

## `Snapshot::viewing`

The server channel or thread on screen, and a thread beside it, by
id: a thread this account isn't in lists while it shows.

## `Snapshot::names`

Who is who, as the service knows them; see [`SharedNames`].

## `SharedNames`

The service's [`Names`], shared with each snapshot rather than copied
into it, so a menu can read a member's roles and timeout when it opens.

## `Live`

A message event from the gateway, for any channel.

## `Live::InteractionCreated`

INTERACTION_CREATE: Discord passed this account's interaction to its
app, which gave it `id`. A message that answers it names that id in
its `interaction_metadata`.

## `Live::InteractionModal`

INTERACTION_MODAL_CREATE: an app answered with a form, as Discord
sends it, with the interaction's `nonce`.

## `Live::InteractionPage`

INTERACTION_IFRAME_MODAL_CREATE: an app answered with a web page to
show in a window, as Discord sends it. SelixyYap doesn't show those.

## `Live::InteractionFailure`

INTERACTION_FAILURE, with Discord's `reason_code`; see
[`interactions::failure_reason`].

## `Live::InteractionSuccess`

INTERACTION_SUCCESS: the app answered.

## `Live::AutocompleteChoices`

APPLICATION_COMMAND_AUTOCOMPLETE_RESPONSE: an app's choices for the
option being typed, as Discord sends them; [`Discord::autocomplete`]
waits for its own.

## `Live::CommandIndexStale`

Kept command indexes are out of date, which
[`Discord::command_index`] then fetches again: a new gateway
session's, GUILD_APPLICATION_COMMAND_INDEX_UPDATE's or
USER_APPLICATION_UPDATE's.

## `Live::ActivityFeedStale`

The Activity panel's feed has something new, to fetch after this long.

## `Live::Notify`

A new message that should notify this account, by its notification settings,
in a server or, with none, a DM.

## `Live::Vote`

Someone voted for an answer of a poll, or took their vote back.

## `Live::ReactionsCleared`

Every reaction, or every one with `key`, was removed.

## `Live::Typing`

Someone else started typing; it lasts about ten seconds unless they type on.

## `Live::Names`

Names were learned, so mentions and authors may render differently.

## `Live::Members`

The member list of the channel last viewed, as it stands now.

## `Live::FavoriteGifs`

The account's favourite GIFs, all of them, as another client or this
one changed them.

## `Live::PlacesUsed`

The servers and channels this account used, as another client counted
them; see [`crate::frecency`].

## `Live::Emojis`

The account's favourite emoji and the emoji it uses, as another
client changed them; see [`crate::frecency::Emojis`].

## `Live::StreamUpdated`

Who watches a stream this account is in, and whether it's paused.

## `Live::StreamEnded`

A stream this account shared or watched ended, with Discord's reason
such as "user_requested" or "stream_full".

## `Live::VoiceChannel`

This account is in `channel`, a voice channel of `guild`: where it
joined, or where someone such as a bot moved it.

## `Live::VoiceElsewhere`

This account joined voice in `guild`, or with [`PRIVATE`] a DM call,
on another client, such as Discord's app on a phone. That takes over
from a call SelixyYap has, which ends without leaving: leaving would end
the other client's call too.

## `Live::VoiceMoved`

Discord moved this account's call in `guild`, or with [`PRIVATE`] its
DM call, to another voice server, which the call connects to.

## `Live::StreamMoved`

Discord moved a stream this account shares or watches to another
server.

## `Live::MfaRequired`

Discord holds a request back until this account confirms with
two-factor authentication, by one of `methods`; the prompt is
answered by [`Discord::finish_mfa`] or [`Discord::cancel_mfa`] with
its id.

## `Live::ServerSettings`

A server's settings changed, as GUILD_UPDATE gives them, for its
settings' pages while they're open.

## `Live::ServerRole`

A role was made or changed, as GUILD_ROLE_CREATE and
GUILD_ROLE_UPDATE give it, for Roles while it's open.

## `Live::ServerRoleDeleted`

A role was deleted, by id.

## `Live::ServerBan`

Someone was banned, as GUILD_BAN_ADD gives them, without a reason,
or unbanned, for Bans while it's open.
