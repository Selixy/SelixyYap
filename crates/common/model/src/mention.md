# `mention.rs`

Mentioning people, roles and channels from the composer: the `@` or `#` word
being typed, who or what it may mean, and the message text that mentions
them on its network.

## `Candidate`

Someone or something a message can mention.

## `Candidate::name`

What follows the `@` in the composer.

## `Candidate::username`

What else names them: a Discord username or a Matrix user id.

## `Candidate::mention`

How a message says it on its network, such as `<@20>` on Discord.

## `Candidate::avatar`

The address of their avatar; see [`crate::chat::DiscordCommand::Pictures`].

## `Candidate::color`

The RGB colour of the name.

## `Candidate::group`

A role or a group such as @everyone, or a channel, rather than a person.

## `Candidate::channel`

A channel, which `#` mentions rather than `@`.

## `Candidate::voice`

A voice channel.

## `Candidate::sigil`

What the composer writes before the name: `#` for a channel, else `@`.

## `Mentioned`

Someone or something a message mentions, as the message shows it.

## `Mentioned::text`

The text in the message, such as `@Bob`.

## `Mentioned::color`

The RGB colour of the role, or of the person's name.

## `Mentioned::at`

Where the text starts in the message's body, a byte offset each time
it mentions them.

## `Target`

Who a mention points at: a user, by Discord or Matrix id, a Discord role,
a channel, by room id, or everyone, as Discord's `@everyone` and `@here` do.

## `link`

The address a mention links to in a message; clicking it opens the person,
role or channel.

## `target`

Who a clicked link mentions: SelixyYap's mention links, and Matrix's links to a user.

## `linked`

Someone's Markdown with its HTML escaped, as [`crate::links::escape_html`]
does, and each mention outside code linked to its target and in its
colour, which the message draws behind it too. A mention is only where
the message's tag for it was, at its offsets, as Discord's client shows
them: `@Bobby` typed as text isn't Bob's. A mention without a colour of
its own takes `link_color`, `0xrrggbb`: the theme's for links.

## `as_typed`

A message's `body` as its author would type it again, to edit: a channel's
name is escaped where it shows, and would go out as text with its backslashes.

## `without_escapes`

`text` without the backslashes that escape its Markdown's punctuation.

## `shift`

Moves each offset into `original` to the same place in `escaped`, which
is `original` with backslashes put in before some of its `<`. The
offsets are in order.

## `ends_name`

Whether a name followed by `after` ends there, rather than going on into a
longer word.

## `MAX_QUERY`

Names longer than this aren't looked up while typing.

## `query`

The `@` or `#` word ending at `cursor`, a byte offset into `text`: where its
sigil is, which one, and what follows it.

## `matching`

The candidates `query` may mean, at most `limit`: names that start with it,
then usernames that do, then names with a later word that does.

## `wire`

`text` with each `@name` or `#channel` of a candidate, outside code, in its
network's form.

## `marks`

Where `text` mentions a candidate, as [`wire`] finds them, each with the
colour the message will draw it in: a role's own, and none for a person,
who takes the colour of mentions, so the composer shows them as the message
will.

## `found`

Each `@name` or `#channel` of a candidate in `text`, outside code, and whom
it names. The longest name that fits wins, so `@Ann Lee` isn't taken for
`@Ann`, and of names that differ only in case the one written so, as a pick
writes it, so `#General` isn't taken for `#general`. Two names written alike
can't be told apart: the first listed wins.
