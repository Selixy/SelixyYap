# crates/selixyyap-core/src/emoji

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `card.rs`

The cards a click on an emoji in a message's text, or on a message's
sticker, opens, as Discord's client shows them: what it is, and, for one
of a server's, the server it is from with how many are online there. Both
clients draw these; what they say is worked out here once.

An emoji in a text is a link ([`unicode_link`], [`custom_link`]) that
[`target`] reads back.

#### `LINK`

The link an emoji's glyph opens, then the emoji's code points in lower-case
hexadecimal, such as `1f62d`, or `c/` and a custom emoji's id.

#### `unicode_link`

The link that opens the card of the emoji with these code points.

#### `custom_link`

The link that opens the card of the custom emoji with this id.

#### `Target`

What a link in a text points at, for the card it opens.

#### `Target::Unicode`

An emoji of Unicode's own, by the emoji itself.

#### `Target::Custom`

A Discord server's custom emoji, by its id.

#### `Target::custom`

A custom emoji's id, or none for one of Unicode's own.

#### `target`

Reads `link` as [`unicode_link`] and [`custom_link`] write it.

#### `DEFAULT_EMOJI`

A Unicode emoji's card says it can be used anywhere.

#### `SERVER_EMOJI`

A server's emoji, in the card of one whose server this account knows.

#### `OTHER_EMOJI`

A server's emoji, in the card of one whose server this account can't
reach: one it never joined, or one that's gone. Its card says only this,
with no count of who's online and no separator, since Discord tells it
nothing.

#### `DEFAULT_STICKER`

A default sticker's card: Discord's own packs are usable anywhere.

#### `SERVER_STICKER`

A server's sticker's card, when the server is one this account can reach.

#### `Card`

What a card shows.

#### `Card::name`

Its name: an emoji's between colons (":sob:", ":pog:"), a sticker's
as the message names it ("sob"); empty for a custom emoji no message
on screen shows.

#### `Card::picture`

A custom emoji's or a sticker's picture, by address.

#### `Card::animated`

A custom emoji whose picture moves.

#### `Card::server`

The server it is from, when it is one this account can reach.

#### `CardServer`

The server a card names, which opens on a click.

#### `CardServer::online`

How many of its members are online, such as "3,999 Online", once
Discord said; empty before.

#### `CardServer::note`

"Discoverable Server", or empty.

#### `CardServer::counts`

How many are online, then what the server is, on one line, as
Discord's card has them.

#### `DISCOVERABLE`

What Discover's note says.

#### `grouped`

`count` with its thousands marked, as Discord writes "3,999".

#### `emoji`

The card of an emoji, `server` being the one its id is listed in.

#### `sticker_id`

The id of the sticker a message's attachment is, from its picture's
address: `/stickers/{id}.png?size=160`, `.gif` or `.json`.

#### `sticker`

The card of message `item`'s attachment `index`, a sticker: its name as
the message names it, and the server it is from when one of this
account's lists it. None when the message or attachment is gone.

### `mod.rs`

Emoji: Discord's and Unicode's, from the Discord crate, and the cards a click
on one opens.
