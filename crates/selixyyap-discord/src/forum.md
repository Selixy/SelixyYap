# `forum.rs`

Forum channels, whose posts are threads, and what a list of their posts
shows of each: see <https://docs.discord.food/resources/channel> and
<https://docs.discord.food/topics/threads#forums>.

## `GUILD_FORUM`

A forum's channel type.

## `GUILD_MEDIA`

A media channel's: a forum whose posts Discord's client shows as a
gallery, with the same fields.

## `REQUIRE_TAG`

A forum channel's flag that each post takes a tag.

## `PINNED`

A post's flag that it's pinned to the top of its forum.

## `CREATION_DATE`

Its `default_sort_order` that sorts posts by when they were made.

## `Forum`

What a forum channel has that a text channel doesn't.

## `Forum::tags`

The tags its posts may take, in the forum's order.

## `Forum::require_tag`

Each post takes a tag.

## `Forum::by_creation`

Its posts sort by when they were made, rather than by their latest
message, as the forum's default sort order says.

## `Forum::reaction`

The emoji a post without reactions offers to react with.

## `Tag`

A tag a forum's posts may take.

## `Tag::moderated`

Only those who may manage threads give it.

## `Emoji`

A Unicode emoji, or a custom one by id.

## `Emoji::of_tag`

An emoji as a tag or a forum's default reaction carries it, by
`emoji_id` and `emoji_name`.

## `Emoji::of_reaction`

An emoji object, as a reaction carries it.

## `parse`

What a forum or media channel object says of its posts; none for
another channel.

## `applied_tags`

The tags a post's channel object gives it, by id.

## `pinned`

Whether a post's channel object says it's pinned.

## `Starter`

A post's first message, as its card in a forum shows it.

## `Starter::author`

Its author, by user id.

## `Starter::content`

Its text in Discord's markup, cut as a thread's newest message is.

## `Starter::reaction`

The reaction most given, and how many gave it, super reactions
among them.

## `Starter::picture`

Its first picture, from a file or an embed, at the size the
card's thumbnail needs, and whether it's a spoiler.

## `THUMBNAIL`

How large a thumbnail SelixyYap asks for: its card shows it at 72px.

## `Starter::of`

A post's first message object; none without an author.
