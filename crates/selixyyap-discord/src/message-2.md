# `message.rs` (2)

## `Interaction`

The interaction an app's message answers, from its
`interaction_metadata`, or the deprecated `interaction` without it.

## `Interaction::id`

The id INTERACTION_CREATE gave it.

## `Interaction::user_id`

Who used it, by id and the name the interaction carries.

## `Interaction::name`

The command used, with its subcommands' names, as `ban user`: for a
form's answer, the command that opened the form. None for a button
or a menu.

## `Interaction::command_type`

[`CHAT_INPUT`], [`USER_COMMAND`] or [`MESSAGE_COMMAND`].

## `Interaction::target_user`

The person a user command was used on, by id and name.

## `Interaction::target_message_id`

The message a message command was used on.

## `Interaction::interacted_message_id`

The message whose button or menu was used.

## `CHAT_INPUT`

An application command's `command_type`: a slash command.

## `USER_COMMAND`

One used on a person, from their menu.

## `MESSAGE_COMMAND`

One used on a message, from its menu.

## `COMPONENT_INTERACTION`

The interaction types whose metadata names what was used.

## `VoiceMessage`

A voice message's recording as Discord describes it, to show before it's
downloaded.

## `VoiceMessage::duration_ms`

How long it plays, in milliseconds.

## `VoiceMessage::waveform`

How loud it is along its length: up to 256 points from 0 to 255.

## `VoiceMessage::of`

A voice message's recording, from its message's flags and its first
attachment's `duration_secs` and base64 `waveform`.

## `Poll`

A message's poll, its votes as Discord counted them when the message
came, with those that came live since.

## `Poll::expiry`

When it closes, in Unix milliseconds.

## `Poll::multiselect`

One may pick several answers.

## `Poll::counted`

The message carried the votes; without them they aren't known,
rather than none.

## `Poll::finalized`

Discord counted the votes for the last time, once it closed.

## `PollAnswer::emoji`

Its emoji as a reaction's key: the emoji itself, or `:name:` for a
custom one, whose id follows.

## `PollAnswer::me`

This account voted for it.

## `Poll::of`

A message's `poll` object.

## `Poll::closed`

Whether it no longer takes votes at `now`, in Unix milliseconds.

## `ThreadLink`

A thread a message leads to, as the message carried it; the thread as
SelixyYap knows it now, if it does, is newer.

## `ThreadLink::messages`

Its messages after the first.

## `ThreadLink::of`

A thread's channel object.

## `Reply::id`

The original message's id.

The original's id, in the reply's channel, empty when Discord
didn't name it.

## `Reply::Unknown`

Discord didn't look the original up, as in the MESSAGE_UPDATE that
brings a link's preview: it may well still be there.

## `Reply::of`

The quote of an original message as Discord sends it.

## `Reply::quoting`

The quote of an original message already parsed.

## `Attachment::dimensions`

The image's width and height.

## `Attachment::preview_url`

The image scaled down by Discord's media proxy, for previews.

## `Attachment::view_url`

The image scaled down to fit the viewer, by the same proxy.

## `Attachment::still_url`

A still picture to show when the preview, a video, can't be shown:
a Tenor or Giphy GIF's first frame.

## `Attachment::video_url`

A video that plays in place of the picture, which is its poster: an
attached video, or a link's through the media proxy.

## `Attachment::link_url`

The address a GIF or moving picture linked on its own was sent as,
which Discord's client keeps it among the favourites by: a GIF's page,
or the picture's own address.

## `Attachment::animated`

It moves: Discord marks it animated, or it's a GIF.

## `Attachment::spoiler`

Marked as a spoiler: by a name starting `SPOILER_`, or by its flags.

## `Attachment::description`

Its alt text, which a screen reader reads in place of the picture.

## `Shown`

Where a message's picture shows.

## `Shown::Message`

With the message's attached files and images.

## `Shown::Embed`

Large, in the embed at this index.

## `Shown::Thumbnail`

Small, beside the text of the embed at this index.
