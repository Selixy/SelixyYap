# `expressions.rs`

Emoji and Stickers, as Discord's server settings have them: the
server's emoji, static and animated, each renamed or deleted at once,
and its stickers in boost levels' slots; a new one comes from a file
chosen, with no editor. Members with Manage Expressions may change
every one, those with Create Expressions only their own.

## `EMOJI_SLOTS`

Each kind's emoji slots without boosts, and with `MORE_EMOJI`.

## `LEVEL_EMOJI_SLOTS`

The slots by boost level when Discord doesn't send `premium_features`.

## `STICKER_SLOTS`

Sticker slots up to each boost level, and level 3's with
`MORE_STICKERS`; the boosts each level takes.

## `STICKER_TAGS_LIMIT`

Discord's API takes up to 200 characters of related emoji.

## `EmojiInput`

Something done on Emoji. Upload Emoji chooses a file, which
[`Action::PickServerPicture`] reads.

## `EmojiInput::Name`

The new emoji's name, as typed.

## `StickerInput`

Something done on Stickers. Upload Sticker opens the form, whose file
[`Action::PickServerPicture`] reads.

## `EmojiUpload`

A new emoji, as its dialog has it.

## `EmojiPage`

Emoji, as Discord sent them.

## `EmojiPage::emojis`

In Discord's order, oldest first.

## `EmojiPage::pending`

Requests sent whose answers haven't come: the list waits for the
last, so one answer doesn't undo another's change.

## `EmojiPage::seen`

The snapshot's emoji when the list came: a new list means
GUILD_EMOJIS_UPDATE, and the page asks again, as Discord's does.

## `EmojiPage::slots`

Each kind's slots, as Discord's client counts them.

## `EmojiPage::answered`

A list Discord sent, unless more answers are still to come.

## `emoji_name`

An emoji's name as Discord's client makes it: only letters, digits and
`_`, at most 32, and at least 2, padded with `_`.

## `StickerDraft`

A sticker's form, while it's open.

## `StickerDraft::editing`

The sticker edited; none for a new one.

## `StickerDraft::file_name`

The chosen file's name.

## `StickerDraft::ready`

Whether it may be sent, as Discord's form decides: a name of 2 to
30, a related emoji, a description empty or of 2 to 100, and a file
for a new one.

## `StickersPage`

Stickers, as Discord sent them.

## `StickersPage::stickers`

In Discord's order, which fills the levels' slots.

## `StickerCard`

A boost level's card on Stickers: the stickers in its slots, how many
it has, and whether the server's level unlocks it.

## `StickerCard::next`

The next sticker goes here.

## `StickersPage::level`

The server's boost level, which `MORE_STICKERS` takes to 3.

## `StickersPage::up_to`

The slots up to `level`.

## `StickersPage::cards`

Discord's four cards, Free Slots and Levels 1 to 3, each holding the
stickers in its slots by their place in the list.

## `StickersPage::write`

A field of the open form, as typed, cut to its field's length.

## `StickersPage::follow`

A new list, keeping who uploaded each sticker it already knew:
GUILD_STICKERS_UPDATE doesn't say.

## `ExpressionRules`

Whether this account may change an emoji or sticker uploaded by
`uploader`: any with Manage Expressions, its own with Create
Expressions.

## `Application::expression_rules`

What this account may do on a server's Emoji and Stickers.

## `Application::emoji_input`

Something done on Emoji.

## `Application::sticker_input`

Something done on Stickers.

## `Application::server_stickers`

A server's stickers changed elsewhere, or by this account.

## `Application::follow_emojis`

Emoji asks Discord again once the snapshot's emoji changed, as
GUILD_EMOJIS_UPDATE changes them, unless its own requests will
bring the list anyway. A page just loaded only notes them.
