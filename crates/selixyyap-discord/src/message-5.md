# `message.rs` (5)

## `Names::forget`

Forgets the quarter of people not seen for longest. What was shown
with them stays as it was, so the version stays.

## `Names::learn_user`

Partial user objects leave the tag out; null takes it away, and
so does turning it off.

## `Names::learn_member`

Learns a member object; its user id is in `user` or `user_id`.

Some member objects leave the roles out.

## `Names::forget_member`

Forgets what's known of someone as a member of a server they left,
were kicked from or banned from.

## `Names::timed_out_until`

When a member's timeout ends, in Unix milliseconds, if they're timed
out as far as SelixyYap knows; it may have ended already.

## `Names::boosting_since`

Since when a member has boosted their server, in Unix milliseconds,
if they do as far as SelixyYap knows.

## `Names::joined_at`

When a member joined their server, in Unix milliseconds, if Discord
has said.

## `Names::members_with_role`

The members known to hold `role` in a server, by user id.

## `Names::shared_roles`

A member's roles in a server, as far as they're known, shared rather
than copied; none when they aren't known.

## `Names::learn_message`

Learns the author and the mentioned users of a message object, and
those of the message it replies to.

A user and their member object are learned together, so someone seen
for the first time doesn't change [`Names::version`]: nothing shown
yet named them.

## `Names::learn_with_member`

Learns a user, and their member object in `guild` when there is one.

## `Names::is_bot`

Whether a user is a bot or an app, as far as it's known.

## `Names::find_users`

Known users whose name starts with `query`, or has a later word that does,
by id; any letter case.

## `Names::user_name`

A user's display name or username, outside any server.

## `Names::username`

A user's username, such as `ann`.

## `Names::nickname`

A member's nickname in a server, when they set one.

## `Names::set_friend_nickname`

Sets or clears the nickname given to a friend.

## `Names::avatar`

The address of the avatar Discord shows for a user: their server
avatar in `guild`, else their own, else a default one.

## `Names::is_official`

Whether a user is one of Discord's own accounts.

## `Names::server_tag`

The server tag a user wears beside their name, if they do.

## `Names::decoration`

The address of the decoration a user wears around their avatar: the
one they set for `guild` where they have one, else their own.

## `Names::decoration_sku`

The SKU behind [`Self::decoration`], which says when it changes
without making the address.

## `Names::nameplate`

The nameplate a user equips, in `guild` or everywhere.

## `Names::plate`

What [`Self::nameplate`] shows, which says when it changes without
making the address.

## `Names::style`

The display name style a user draws their name with, in `guild` or
everywhere.

## `Names::avatar_hash`

The avatar hash [`Self::avatar`] makes a user's address from outside
servers; none for one who set none.

## `Names::render`

Discord Markdown for SelixyYap: mentions, custom emoji and timestamps
become text.

## `Names::render_mentions`

[`Names::render`], with the users and roles the message mentions:
each with the text it shows for them and where that text starts, each
time, as Discord's client draws a mention where its tag was, and
where `@everyone` or `@here` is.

## `Names::render_tags`

[`Names::render`], telling `rendered` of each tag shown as text: the
tag, where its text starts and the text. `@everyone` and `@here` are
tags of their own, as Discord's client finds them anywhere but after
a backslash.

## `Names::tag`

Anyone who may start a thread names it, and the name
shows inside others' Markdown: it's escaped to show as
typed.

## `push_text`

Pushes text outside tags onto `rendered`, telling `rendered_tag` of each
`@everyone` and `@here` in it that no backslash escapes.

## `Mention`

Someone or something a message mentions, as [`Names::render_mentions`]
finds them.

## `Mention::text`

The text the message shows for them, such as `@Ann`.

## `Mention::at`

Where the text starts in the rendered message, a byte offset each
time it mentions them.

## `MentionTarget`

Who a [`Mention`] is of.

## `MentionTarget::User`

A user, by id.

## `MentionTarget::Role`

A role, by id.

## `MentionTarget::Channel`

A channel of the server the message is in, by id.

## `MentionTarget::Everyone`

`@everyone` or `@here`.

## `escape_markdown`

`text` with Markdown's punctuation escaped by backslashes.
