# `emoji.rs`

Emoji as the window names and finds them: the `:name` word being typed
and what it suggests, a custom emoji's key and what it puts in a message,
a reaction's shortcode, and the names Discord's settings keep favourite
and used emoji by ([`discord_key`], [`discord_name`]), from Discord's own
table where it differs from GitHub's shortcodes ([`names`]).

What draws an emoji is the client's: the functions that list emoji take
whether one can be drawn.

## `NEWEST`

Windows 11 and the Noto Color Emoji builds SelixyYap is tested with draw Unicode
15.0; newer emoji would show as empty boxes.

## `custom_key`

A custom emoji's reaction key, Discord's `name:id`.

## `composer_text`

What an emoji puts in the composer: the emoji itself, or a custom emoji's
`:name:`, which goes out in Discord's form; see `selixyyap_model::chat::wire_emoji`.

## `title`

An emoji's name as a picker shows it: "Thumbs up", or a custom one's
`:name:`.

## `shortcode`

A reaction's emoji as Discord's client names it: `:name:` for a custom
one, whose key is already that, and the first shortcode of a Unicode one
that's a word, such as `:thumbsup:` rather than `:+1:`; the emoji itself
without one.

## `MIN_QUERY`

Emoji names shorter than this aren't looked up while typing, as on Discord.

## `query`

The `:name` word ending at `cursor`, a byte offset into `text`: where its
`:` is, and the name so far, of at least two letters.

## `Found`

An emoji a list offers: its key (the emoji, or a custom one's `name:id`)
and the name it's offered by.

## `suggestions`

Suggestions for a `:name` being typed, at most `limit`: emoji whose name
starts with `query`, then those whose name contains it, a server's custom
emoji first, of the Unicode ones those `drawn` says the client draws. Each
is named by its `:name:`.

## `offered`

Whether a list offers this Unicode emoji: one of the versions Discord's
client offers that the client draws.

## `discord_key`

The picker's key for an emoji as Discord's settings name it, and whether it
may be used here: a custom emoji's id, found in `custom`, or a Unicode
emoji's Discord name, such as `slight_smile`, `thumbsup_tone2`,
`person_tone1_bald` or `flag_fr`, from Discord's own names where they differ
from GitHub's shortcodes. `None` for a custom emoji not there, or a name
SelixyYap doesn't know. A number can be a Unicode emoji's name too: `100`.

## `discord_name`

The name Discord's settings keep the emoji of picker key `key` by, as
[`discord_key`] reads it back: a custom emoji's id, or a Unicode emoji's
Discord name without its skin tone, as Discord's client stars the emoji
itself.

## `country_flag`

The flag `flag_xx` names, from its country's two letters: GitHub's shortcode
`cl` is the CL button, not Chile's flag.

## `discord_keys`

The picker's keys of the emoji `names`, those Discord's settings name, and
whether each may be used here, leaving out those there's no showing.

## `category`

Unicode's categories as the pickers head them, with the emoji each is
shown by on the picker's rail. The names are English, for the window to
translate where it shows them.

## `matches`

The Unicode emoji whose name or a shortcode holds `query`, lowercase.
