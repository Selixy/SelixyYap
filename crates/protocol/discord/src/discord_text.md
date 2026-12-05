# `discord_text.rs`

A Discord text channel in SelixyYap's conversation view. SelixyYap keeps the open
channel's loaded messages in memory, and those of channels open lately,
so going back to one shows it at once; history loads from Discord and
live changes arrive through the gateway. See docs/discord/README.md.

## `MAX_CHARS`

Discord's message length limit without Nitro, in characters.

## `TYPING`

How long someone shows as typing after Discord says they started.

## `TYPING_AGAIN`

How often Discord hears that this account is still typing.

## `MEMBERS_WAIT`

How long an open channel waits for its member list before saying none came.

## `SAVE_EVERY`

How often changed channels' newest messages go to disk; see
[`selixyyap_discord::cache`].

## `MAX_SAVE_BYTES`

Saving a file holds it in memory first.

## `MAX_VIDEO_BYTES`

The largest video that plays, past Discord's 500 MB limit for Nitro.

## `MAX_VOICE_MESSAGE_BYTES`

The largest voice message that plays: Discord's are Opus at a few
kilobytes a second, so this holds an hour of one.

## `Done`

Work for the open channel that finished in the background.

## `Done::generation`

[`OpenChannel::generation`] when it was asked for.

## `Done::Original`

The original a reply answers: none once it's gone.

## `Done::Failed`

An action failed; the reason is for the person.

## `Done::ReactionRefused`

A reaction shown at once was refused: it goes back as it was.

## `Done::Typing`

Someone may have stopped typing.

## `Done::MembersLate`

A channel opened a while ago; its member list should have come by now.

## `Wake`

What woke the Discord side of the chat actor.

## `Wake::Save`

Time to put changed channels on disk.

## `Chat`

The linked Discord account in the chat actor: its connection and the open
channel. The chat actor owns it beside Matrix and voice.

## `Chat::video`

The video playing in the open channel or the thread beside it.

## `Chat::video_sound`

How loud the last video played, and whether muted: the next plays
the same.

## `Chat::voice_message`

The voice message playing, or paused, in the open channel or the
thread beside it.

## `Chat::drop`

What changed since the last save goes to disk before SelixyYap closes.

## `Chat::start`

Connects when this device has a linked account; without one, there's
nothing to start.

## `Chat::play_voice_message`

Plays a voice message on from where it paused, or from the start in
place of any other once its recording downloads. With `moved_to`, it
moves there instead, playing or paused as it was, or in place of any
other waits there paused.

## `Chat::play_video`

Plays an attachment's video in place of its poster, as it downloads,
in place of any other.

## `Chat::wait`

Waits for Discord. Cancel safe: the chat actor handles what it returns.

## `next_video`

What the playing video next does, or never without one.

## `next_voice_message`

What the voice message playing next tells, or never without one.

## `changed`

The next snapshot, or never after the connection is gone.

## `next_live`

The next message event, or never after the connection is gone.

## `NOT_LINKED`

Why Discord commands fail when no account is linked.

## `without`

Answers a command for Discord while Discord isn't running, which `why`
explains: it fails, so nothing waits on it.
