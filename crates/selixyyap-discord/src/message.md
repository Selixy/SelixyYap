# `message.rs`

Discord messages as SelixyYap shows them. Parsing keeps the raw content, and
rendering replaces mentions with the names known when it runs, so names
learned later show on messages already loaded.

## `DISCORD_EPOCH_MS`

Discord counts from the first second of 2015.

## `FORWARD`

The reference of a forward, which carries a copy of the message it
forwards in `message_snapshots`.

## `USER_INSTALL`

The key of `authorizing_integration_owners` for an app installed on a
user's account rather than in a server.

## `SUPPRESS_EMBEDS`

The message flag that hides its embeds.

## `EPHEMERAL`

The message flag of an app's answer only the person who used the app
sees, which Discord keeps out of the channel's history.

## `LOADING`

The message flag of an app's answer still to come: the app is
"thinking".

## `IS_VOICE_MESSAGE`

The message flag of a voice message, whose only attachment is its
recording.

## `WAVEFORM_POINTS`

The most of a voice message's waveform Discord sends: a byte for each
point.

## `FORWARDABLE_FLAGS`

The message flags Discord's client forwards a message with: crossposts,
hidden embeds, threads, @silent, voice messages, forwards and the like,
but not ephemeral or loading messages, or flags it doesn't know.

## `STICKER_PNG`

Missing sticker formats default to PNG.

## `use crate::stickers::MESSAGE_SIZE as STICKER_SIZE;`

The size Discord shows stickers at.

## `IS_SPOILER`

The attachment flag that marks a spoiler.

## `IS_ANIMATED`

The flag of an attachment, or an embed's picture, that moves.

## `animated`

Whether an attachment or an embed's picture moves: Discord marks it
animated, or it's a GIF.

## `Page`

A page of a channel's history, oldest first.

## `Page::messages`

The messages SelixyYap shows, which may be fewer than Discord sent.

## `Page::oldest`

The snowflake of the oldest message Discord sent, shown or not;
earlier history is before it.

## `Page::full`

Discord sent a whole page, so there may be more beyond it: before
it, or for a page after a snowflake, after it. For a page around a
snowflake, the half before it was whole.

## `Page::newest`

A page around a snowflake reaches the channel's newest message: the
half from the snowflake on wasn't whole.

## `Message::nonce`

The client's nonce, on messages this account sent.

## `Message::author`

The author's name from the message itself, used until a better one is known.

## `Message::bot`

The author is a bot or webhook, which Discord tags.

## `Message::content`

Discord Markdown with mentions still as `<@id>`.

## `Message::system`

Shown after the author's name instead of content, for joins, pins
and calls.

## `Message::notice`

What such a notice tells of, which its icon and links show.

## `Message::attachments`

Its files, then its embeds' pictures.

## `Message::components`

Its buttons and menus, or for a message of components alone, all it
shows; their pictures and files are among `attachments`.

## `Message::editable`

Content can be edited by its author: an ordinary message or reply.

## `Message::mentions`

Who it mentions, by user id, including the author of the message it
replies to when the reply pings them.

## `Message::mention_roles`

The roles it mentions, by id, as Discord counts them: only those the
author may mention.

## `Message::mention_everyone`

It mentions @everyone or @here, and its author may.

## `Message::thread`

The thread started from it, or that a notice of one names.

## `Message::pinned`

Among its channel's pinned messages.

## `Message::forwarded`

Forwarded from another message, whose content, files and embeds it
shows as its own.

## `Message::forwardable`

Can be forwarded, as Discord's client decides from the message
alone: written, and without a poll, a call or an activity.

## `Message::undeletable`

Not even its author may delete it: a call's notice, or a thread's
first message, which shows the one it was started from.

## `Message::invoker`

Who ran the command it answers, for an app installed on their
account, who may delete it as their own.

## `Message::interaction`

The interaction it answers: whose, and the command they used.

## `Message::poll`

The poll it asks, if it's one.

## `Message::ephemeral`

An app's answer only this account sees ([`EPHEMERAL`]): it isn't in
the channel's history, and it's never kept on disk.

## `Message::loading`

An app's answer still to come ([`LOADING`]), shown as the app
thinking until Discord updates it.

## `Message::voice`

What a voice message's recording, its first attachment, sounds like.
