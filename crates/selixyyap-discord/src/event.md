# `event.rs`

The gateway's dispatched events by name, parsed once as they arrive so
the rest of the crate matches on [`Event`] rather than on strings.

## `events`

Declares [`Event`] from each event's variant and Discord's name for it.

## `Event`

A dispatched event's name: one SelixyYap acts on, or another.

## `Event::Other`

One SelixyYap doesn't act on, by Discord's name.

## `Event::parse`

The event Discord names `name`.

## `Event::name`

Discord's name for the event.

## `ReadySupplemental`

What READY left out to be smaller: DMs, presences, voice states.

## `InteractionCreate`

This account's interactions, by their nonce: Discord passed one to
its app, the app answered, or it failed.

## `InteractionModalCreate`

An app answered an interaction with a form, or with a web page.

## `ApplicationCommandAutocompleteResponse`

An app's choices for an option being typed in a command.

## `GuildApplicationCommandIndexUpdate`

A server's command index changed.

## `UserApplicationUpdate`

An app this account installed for itself changed, or went: its own
command index did.

## `MessageAck`

This account read a channel, here or on another device.

## `MessageReactionAddMany`

Reactions several people added within moments, in one event: the
web client's capabilities, which SelixyYap sends, ask for these in
place of a MESSAGE_REACTION_ADD each.

## `MessagePollVoteAddMany`

Votes several people cast within moments, as with reactions.

## `GuildMemberRemove`

Someone left a server, or was kicked or banned from it.

## `GuildMembersChunk`

Members SelixyYap asked for, by id or by a search.

## `RateLimited`

Discord refused a gateway command for being sent too often.

## `GuildMemberListUpdate`

The member list of a channel SelixyYap subscribed to.

## `GuildBanAdd`

Someone was banned from a server, or unbanned.

## `UserNoteUpdate`

This account's note on someone changed.

## `ContentInventoryInboxStale`

The Activity panel's feed has something new to fetch.

## `GuildScheduledEventCreate`

A server's scheduled event, which its header counts.

## `ThreadCreate`

Threads: one made, or that this account joined or was added to.

## `ThreadListSync`

A channel's active threads, when this account comes to see it.

## `ThreadMemberUpdate`

This account's membership of a thread changed: its settings there.

## `ThreadMembersUpdate`

Someone joined or left a thread, this account among them.

## `CallCreate`

Calls in DMs and group DMs.

## `StreamCreate`

Go Live streams this account shares or watches.

## `VoiceChannelEffectSend`

Someone sent a soundboard sound or an emoji into this account's call.

## `VoiceChannelStartTimeUpdate`

A voice channel's session started, as its first person joined, or
ended, as its last left.

## `ChannelInfo`

A server's channels' extra fields, asked for with op 43.

## `SoundboardSounds`

A server's soundboard sounds, asked for with op 31.

## `SessionsReplace`

This account's sessions on every device, and what each shows it doing.

## `PassiveUpdateV1`

Large servers' voice states, channels and members until subscribed.

## `UserSettingsProtoUpdate`

The account's settings, in protobuf.

## `UserGuildSettingsUpdate`

Notification settings, per server or for DMs.

## `UserConnectionsUpdate`

This account's linked services changed; the event doesn't say how.

## `Event::is_stream`

One of the events about a Go Live stream.
