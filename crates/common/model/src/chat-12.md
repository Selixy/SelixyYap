# `chat.rs` (12)

## `Poll::voted`

This account voted.

## `ChatMessage::highlighted`

Whether the timeline highlights it: a mention always, as Discord's
client does, and a reply to this account's message while it's `new`.

## `first_new`

Where a timeline's new messages start: the index of the first after
`seen`, the message last read when it opened or its newest then. A
Discord message is after it by its snowflake, which holds even when
`seen` isn't loaded. It's past the end
while `seen` isn't known, or the timeline doesn't have it.

## `History`

How loading history ended.

## `History::Loaded`

It's in the timeline. With `start` the room's first message is
loaded, so there's nothing before it; with `present` its newest is,
so the timeline follows live messages. Without `present` it's a
window of older messages, which live ones don't go in.

## `History::Failed`

It failed, and [`Event::RoomError`] said why.

## `Direction`

Which history a page loaded; see [`Event::HistoryLoaded`].

## `Direction::Earlier`

[`Command::Earlier`].

## `Direction::Later`

[`Command::Later`].

## `Direction::Around`

[`Command::Around`].

## `Direction::Kept`

What's kept of a Discord channel shows, with its newest page on its way,
which may bring messages newer than those: a "New" divider waits for it.

## `Direction::Latest`

The newest page of a Discord channel, as it opens or loads again:
what shows of it by then is all there is.

## `SendOptions`

How a message goes, besides what it says.

## `SendOptions::quiet_reply`

A reply that doesn't notify the person it replies to.

## `SendOptions::silent`

A message that notifies nobody, as Discord's `@silent` sends it.

## `Command`

What the UI asks of the networks and voice. [`Command::route`] decides
which of them carries out each one.

## `Command::Discord`

For the linked Discord account alone.

## `Command::Bridge`

For the messengers a sidecar carries: linking and unlinking them.

## `Command::Open`

Show a room. Every network hears it, so each closes its own open room
when another network's room opens.

## `Command::Aside`

Show a Discord thread, by room id, beside the open room, as Discord
opens a thread from its channel; or with none, stop. Its timeline
comes as the open room's does.

## `Command::CloseRoom`

Close the open room, on every network.

## `Command::Send`

Queue a Markdown message, optionally replying to an item, with the
files at `files`.

## `Command::Forward`

Forward an item of the open room to `target`, then send `note` there
as a message of its own, if any. On Discord, `silent` notifies
nobody of either, as `@silent` does.

## `Command::Reactors`

Who reacted to an item with `key`: up to `limit` of them, after the
one with id `after`. [`Event::Reactors`] follows.

## `Command::Vote`

Vote for `answers` of a Discord poll in place of this account's vote;
none takes it back.

## `Command::SendPoll`

Post a poll in a Discord conversation. [`Event::PollPosted`] follows.

## `Command::EndPoll`

Close this account's Discord poll now.

## `Command::Voters`

Who voted for `answer` of a Discord poll, as [`Command::Reactors`]
asks who reacted. [`Event::Reactors`] follows, with the answer's id
as its key.

## `Command::RemoveReactor`

Remove someone else's reaction to an item, as a Discord moderator.

## `Command::Pin`

Pin a Discord message to its channel's pinned messages, or unpin it.

## `Command::SaveAttachment`

Save the attachment at `index` in an item's attachments.

## `Command::CopyAttachment`

Download the picture of the attachment at `index` in an item's
attachments, for the clipboard; it arrives as [`Event::Copied`].

## `Command::ViewImage`

Download an image attachment at viewing size; it arrives as
[`Event::Image`].

## `Command::PlayVideo`

Play an attachment's video where its poster shows, at most `width`
by `height` pixels, on `speakers`, stopping any other; it goes as
[`Event::Video`].

## `Command::Video`

Control the video playing.

## `Command::PlayVoiceMessage`

Play a voice message's recording on `speakers`, from where it was
paused, or from the start in place of any other; it goes as
[`Event::VoiceMessage`].

## `Command::MoveVoiceMessage`

Move a voice message to `at_ms` into its recording, playing or
paused as it was; in place of any other, it loads to wait there
paused on `speakers`.

## `Command::PauseVoiceMessage`

Pause the voice message playing.

## `Command::TuneVoiceMessage`

Play the voice message playing as fast and loud as this says.

## `Command::FindPeople`

Look for people to start a DM with; each network answers with
[`Event::People`].

## `Command::StartDm`

Open the DM with someone [`Event::People`] found, starting it if there's none;
[`Event::DmStarted`] follows.
