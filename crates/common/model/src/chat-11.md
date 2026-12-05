# `chat.rs` (11)

## `CardOption`

An option of a select menu in an app's message.

## `CardOption::emoji`

Shown before its label: the emoji itself, or a custom one by
`:name:`.

## `ChatMessage::id`

Stable row key across the local echo and its remote event.

## `ChatMessage::item`

The timeline item that actions apply to: `e:` event ID or `t:` transaction ID.

## `ChatMessage::application_id`

The Discord app that owns interactive components, when one is known.

## `ChatMessage::interaction`

The Discord interaction it answers, by its id.

## `ChatMessage::used`

The command whose answer it is, which shows above it as Discord's
"{user} used /{name}", when it doesn't quote a message instead.

## `ChatMessage::sender`

The author's user ID, which tells apart people sharing a display name.

## `ChatMessage::spoilers`

Its text hides what's between `||` until clicked, as Discord's does.

## `ChatMessage::avatar`

The address of the author's avatar; see [`DiscordCommand::Pictures`].

## `ChatMessage::decoration`

The address of the decoration the author wears around it, and how
they draw their name.

## `ChatMessage::color`

The RGB colour of the author's name, from their highest coloured
Discord role.

## `ChatMessage::bot`

The author is a Discord bot or webhook.

## `ChatMessage::tag`

The server tag the author wears by their name, on Discord.

## `ChatMessage::forwarded`

Forwarded on Discord: its body, files and embeds are the original's.

## `ChatMessage::new_member`

The author joined the server in the last week, which Discord marks
by their name as a new member.

## `ChatMessage::formatted`

The body is Markdown source whose sender also sent formatting.

## `ChatMessage::timestamp`

Seconds since the Unix epoch; zero when unknown.

## `ChatMessage::blocked`

From someone this account blocked: it shows collapsed until asked for.

## `ChatMessage::mentions_me`

Mentions this account or a group it's in, other than as a reply to
its message. The timeline highlights it.

## `ChatMessage::replies_to_me`

Replies to this account's message, which the timeline highlights
while it's new; see [`Self::highlighted`].

## `ChatMessage::attachments`

Files and images, in the order the sender attached them, then the
pictures of `embeds`.

## `ChatMessage::cards`

A Discord app's buttons and menus, or for a message made of
components, all it shows.

## `ChatMessage::mentions`

Who and what the body mentions, which it links to.

## `ChatMessage::emoji`

The Discord custom emoji its body and reactions show.

## `ChatMessage::can_forward`

A sent message whose content can be sent again to another conversation.

## `ChatMessage::pinned`

Among its conversation's pinned messages.

## `ChatMessage::can_pin`

This account may pin it, or unpin it: [`Command::Pin`].

## `ChatMessage::thread`

The Discord thread it started, or that it tells of.

## `ChatMessage::poll`

The Discord poll it asks.

## `ChatMessage::voice`

A Discord voice message's recording, its first attachment, which
plays in place of a file card: [`Command::PlayVoiceMessage`].

## `ChatMessage::notice`

What it tells of, when it's a notice in place of a message, such as
Discord's that someone pinned one; its body says it after its
author's name.

## `Notice`

A notice in place of a message, as Discord's client marks it: with an
icon, its author's name, and what it tells of.

## `Notice::text`

What follows the author's name, such as "joined the server."

## `NoticeKind::Pinned`

Its author pinned a message, by item, which it links to.

## `Poll`

A Discord poll as a message shows it.

## `Poll::expiry`

When it closes, in seconds since the Unix epoch.

## `Poll::finalized`

It takes votes no more: Discord counted them for the last time.

## `Poll::multiselect`

One may pick several answers.

## `Poll::can_end`

This account may close it now: its author.

## `PollAnswer::emoji`

Its emoji, as a reaction's key: the emoji itself, or `:name:` for a
custom one, among the message's [`ChatMessage::emoji`].

## `NewPoll`

A Discord poll to post.

## `NewPoll::hours`

How long it takes votes, in hours.

## `NewPollAnswer::emoji`

The emoji itself, or a custom one's `name:id`, as a reaction takes it.

## `Poll::closed`

Whether it takes votes no more at `now`, in seconds since the Unix epoch.
