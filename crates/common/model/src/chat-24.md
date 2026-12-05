# `chat.rs` (24)

## `Event::OAuthAuthorized`

The address [`DiscordCommand::AuthorizeOAuth`] sends the person
to next, for the link with this query, or why it didn't.

## `Event::MentionGroups`

The roles and groups a message in a room may mention.

## `Event::MemberMatches`

Members whose names start with `query`, for mentioning.

## `Event::Typing`

Who else is typing in a room now, by name.

## `Event::Picture`

A picture [`DiscordCommand::Pictures`] asked for, decoded.

## `Event::Bridge`

What the sidecar says of the linked messengers.

## `Event::messages`

Shared, so a backend can send rows that didn't change again
without copying them.

## `Event::HistoryLoaded`

A page of history [`Command::Earlier`], [`Command::Later`] or
[`Command::Around`] asked for, or a Discord channel's newest, is in
the room's timeline, or why there's none.

## `Event::HistoryUnavailable`

The open room's earlier history isn't on this device, whatever
pages load: its first message shown isn't the conversation's first.

## `Event::Members`

The open room's joined members, by role and then name.

## `Event::SendResult`

The send queue accepted or refused a message; delivery shows on its timeline item.

## `Event::Reactors`

[`Command::Reactors`]'s page, or [`Command::Voters`]', or why it
didn't come.

## `Event::PollPosted`

[`Command::SendPoll`]'s poll went up in `room`, or why it didn't.

## `Event::Forwarded`

A message was forwarded to `room`, with the message added to it, or
what fell short.

## `Event::Draft`

A draft saved by an earlier run.

## `Event::Copied`

The picture [`Command::CopyAttachment`] downloaded: the file as it
came, for the clipboard; or why it couldn't.

## `decode_preview`

Decode an image with dimension and allocation limits, then shrink it for the timeline.

## `decode_view`

Decode an image for the viewer, shrunk to fit a large window.

## `decode_picture`

Decode an image with dimension and allocation limits, shrunk to fit `width`
by `height`. A smaller image keeps its size: enlarging it would blur it
and cost memory, and the viewer sizes images from their own dimensions.

## `decode_picture_at`

The picture in `file`, as [`decode_picture`] decodes one, read where it
is: none of it is copied to memory, and an animation's frames come from
the file as they show.

## `decode_kept_picture`

[`decode_picture`], with an animation reading its frames from `kept`
when it's `data`'s file, rather than from a copy of `data`.

## `decode_svg`

An SVG drawn to fit `width` by `height`, keeping its shape. Only for Discord's
own assets: [`decode_picture`] leaves SVGs out, as anyone can upload a file.

## `decode_animation`

An animated GIF, PNG or WebP, shrunk to fit `width` by `height`; none for
a still picture, or when its first frame fails. Only the first frame is
decoded: the others' timings come from their headers, so a long GIF opens
as fast as a short one, and a frame that fails later leaves the one
before it showing.

## `frame_delays`

How long each frame of a GIF, an animated PNG or a WebP shows, in
milliseconds, read from the frames' headers without decoding a picture,
as the image crate gives them.

## `gif_delays`

A GIF's frames' delays, which it gives in hundredths of a second, up to
the first that fails.

## `apng_delays`

An animated PNG's frames' delays, from their `fcTL` chunks, as fractions
of a second; as many as its `acTL` says it has.

## `apng_plays`

How many times an animated PNG says it plays, from its `acTL` chunk; 0
for ever, as the standard says.

## `webp_delays`

An animated WebP's frames' durations, in milliseconds, from their `ANMF`
chunks.

## `image_frames`

An animated GIF, PNG or WebP's size and frames, which decode as they're
taken; none for a still picture.

## `shrink`

A frame as RGBA at `width` by `height`, which it's no smaller than.

## `fit`

`width` by `height` shrunk to fit `max_width` by `max_height`, never
enlarged, keeping its shape.

## `Animation::lottie`

A Lottie sticker's, whose frames show for `delays`: `data`, read from
`kept` when that's its file.

## `Animation::video`

A video's, whose frames show for `delays`: `data`, read from `kept`
when that's its file.

## `Notification`

A new message that should notify the person, by their notification settings on its
network.

## `Notification::room`

The conversation it came in.

## `Notification::body`

The message as plain text.

## `Notification::avatar`

The address of the author's picture; see [`DiscordCommand::Pictures`].

## `Notification::mention`

It mentions this account, rather than notifying as any message there does.

## `Alert`

A notification ready to show: its conversation, a title naming who wrote where, the
message, and the author's picture when SelixyYap has it.

## `Alert::call`

A call ringing this account, rather than a message.

## `Alert::mention`

A message mentioning this account.
