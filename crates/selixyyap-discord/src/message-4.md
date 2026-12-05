# `message.rs` (4)

## `Tag::parse`

A user object's `primary_guild`; none for a person who doesn't wear
it, who turned it off, whose server has no tag, or who hasn't taken up
their server's changed tag yet, for whom `identity_enabled` is null.

## `SavedTag`

A person's tag as saved: their user id, its server's id, text and badge
address.

## `SavedNames`

[`Names`] as saved to disk, where maps keyed by server and user become
lists.

## `SavedNames::tags`

Each person's tag, as saved before its server was kept: user id, text
and badge address. Only read, for tags that show until their server
comes with the next user objects.

## `SavedNames::server_tags`

Each person's tag.

## `SavedNames::decorations`

Avatar decorations' SKUs by user id.

## `SavedNames::nameplates`

Nameplates by user id: their SKU and palette.

## `SavedNames::member_decorations`

The same as members of a server, by server and user id.

## `SavedNames::styles`

Display name styles, by user id and by server and user id.

## `SavingNames`

[`Names`] serialized as [`SavedNames`]; see [`Names::saving`].

## `SavingNames::serialize::List`

A list serialized from the iterator its function makes.

## `Id`

A Discord id, a snowflake, as [`Names`] keeps people and servers by:
eight bytes, where its text takes 24 and an allocation of its own.

## `member_key`

A server's and a member's ids.

## `Text`

An id saved as the text Discord sends it as, as the file always had it.

## `Names`

Who is who, learned from the gateway and from messages.

## `Names::users`

Display names by user id.

## `Names::usernames`

Usernames by user id, such as `ann` for Ann.

## `Names::bots`

The bots and apps among them, which nobody invites to a server.

## `Names::nicknames`

Server nicknames by server and user id.

## `Names::friend_nicknames`

Friend nicknames by user id, set by this account.

## `Names::members`

Members whose server profile is known, with or without a nickname.

## `Names::avatars`

Avatar hashes by user id, of those who set one.

## `Names::tags`

The server tags of those who wear one, by user id.

## `Names::officials`

Discord's own accounts, such as the one that sends its official
messages, which a DM list marks.

## `Names::member_avatars`

Server avatar hashes by server and user id.

## `Names::decorations`

The SKUs of the avatar decorations people equip, by user id.

## `Names::nameplates`

The nameplates people equip, by user id.

## `Names::member_decorations`

What a member equips for one server alone, which shows there in place
of what they equip everywhere, by server and user id.

## `Names::styles`

Display name styles, of those who have one, everywhere and per server.

## `Names::collectible_pictures`

The addresses of collectibles' pictures by SKU, one for all who wear
it and every message and row that shows them. The shop's size bounds it.

## `Names::roles`

Members' roles by server and user id, for the colour of their name.
Member lists and the core share each, rather than copying it.

A member's roles in a server, as far as they're known.

## `Names::timeouts`

When members' timeouts end, in Unix milliseconds, by server and user
id: only those timed out, while SelixyYap runs.

## `Names::boosts`

Since when members have boosted their server, in Unix milliseconds,
by server and user id: only those boosting it, while SelixyYap runs.

## `Names::joins`

When members joined their server, in Unix milliseconds, by server and
user id, where Discord's member objects say; none for one who left
and rejoined.

## `Names::version`

Changes whenever a name, avatar or role of someone known changes, so
what was shown with them can tell it's out of date. Someone new
changes nothing shown, which was rendered after learning them.

Changes whenever what [`Names::name`], [`Names::avatar`],
[`Names::roles`] or [`Names::render`] give may have.

## `Names::seen`

When each person was last learned or looked up, by user id, counted
in `ticks`; those not seen for longest go first once there are too
many. Looking up only reads, so these count atomically.

## `KEPT_PEOPLE`

People whose names are kept, at most. SelixyYap shows the authors of the
channels it keeps, 41 of up to 200 messages each, and 40 member lists of
100 rows; every message Discord sends from any server teaches it one
more. One person in one server, with two roles, takes about 260 bytes.

## `changed`

Sets `key` to `value`, or removes it for none; whether that changed it.

## `Names::saving`

These names as [`SavedNames`], serialized straight from the maps
rather than from a copy of them: 20,000 people take 17 MiB.

## `Names::touch`

Notes that `user` was looked up just now; whether they were known.

## `Names::saw`

Notes that `user` was learned just now, and forgets the quarter of
people not seen for longest once there are too many; whether they
were known before.
