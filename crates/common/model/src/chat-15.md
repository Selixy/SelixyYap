# `chat.rs` (15)

## `CommandRun::files`

The files of its attachment options, in order, which go in the same
request: an attachment option's `value` is its file's place here, as
`"0"`. An autocomplete sends none.

## `SavedAccount`

A Discord account saved on this device, as the account switcher shows
it: its id, name and avatar.

## `AccountLogin`

Whether Discord still accepts a saved account's login, as Discord's
account list checks it: being checked, accepted, or refused ("Please
log in again.").

## `SavedAccountsCommand`

Work on the saved accounts while no account is signed in: check every
login, or sign one account out and forget it.

## `DiscordCommand`

Commands only the linked Discord account carries out.

## `DiscordCommand::Reconnect`

Offline, connects again now rather than after the wait.

## `DiscordCommand::ActivityFeed`

Fetches the Activity panel's feed; [`Event::ActivityFeed`] follows,
and [`Event::ActivityFeedDue`] when it's time to ask again.

## `DiscordCommand::ActivityPeople`

Who of these people a channel's Activity panel may show;
[`Event::ActivityPeople`] follows.

## `DiscordCommand::PrefetchPictures`

Downloads these pictures for the disk cache alone, decoding none and
holding none in memory: what a start prefetches so that the picker's
first look finds its emoji kept. See [`Pictures::prefetch`].

## `DiscordCommand::PrefetchHistory`

Fetches a channel's newest messages into the disk cache, for a channel
the pointer came to, so opening it shows them at once. Nothing shows
meanwhile, and a channel fetched or open a moment ago is not fetched again.

## `DiscordCommand::Interact`

Uses a bot's button or select menu, or submits the form it opened,
as the person just did. [`Event::InteractionSucceeded`],
[`Event::InteractionFailed`], [`Event::InteractionModal`] or, with no
word from Discord, [`Event::InteractionSettled`] follows, by its nonce.
See `discord_text/interactions.rs`.

## `DiscordCommand::CommandIndex`

The commands of `room`: its server's command index, or its DM's,
with the user-installed apps'. Sent only once the person types `/`,
never ahead; the service keeps each index until Discord says it
changed. [`Event::CommandIndex`] follows. See
`discord_text/app_commands.rs`.

## `DiscordCommand::RunCommand`

Runs an app's command in `room`, as typed or chosen from a menu.
[`Event::InteractionCreated`] follows once Discord passed it to the
app, then [`Event::InteractionSucceeded`],
[`Event::InteractionFailed`], [`Event::InteractionModal`] or
[`Event::InteractionSettled`], by its nonce. See
`discord_text/interactions.rs`.

## `DiscordCommand::Autocomplete`

Asks an app for its choices for the option being typed, on a
keystroke in it, once typing pauses for 300 ms.
[`Event::AutocompleteChoices`] follows for the newest alone; an
older one, or one the app didn't answer, gets nothing.

## `DiscordCommand::DismissEphemeral`

Hides the ephemeral message `item` in `room`, as Discord's "Dismiss
message" does: only here, with no request, for good.

## `DiscordCommand::GifCategories`

The GIF picker's home: trending terms with a GIF each, and a GIF for
"Trending GIFs"; [`Event::GifCategories`] follows.

## `DiscordCommand::PrefetchFavorites`

Fetches ahead the favourite GIFs at these addresses that are cheap to
keep, videos and small files; a tile makes the others'
thumbnails when it first shows. The list is the whole set: what's kept
of a GIF no longer favourited goes.

## `DiscordCommand::Gifs`

GIFs for a search, or with `None` those trending; [`Event::Gifs`]
follows.

## `DiscordCommand::GifSuggestions`

Terms to search for instead of one; [`Event::GifSuggestions`] follows.

## `DiscordCommand::GifPicked`

Tell Discord's GIF provider a search for `query` led to the GIF `id`.

## `DiscordCommand::FavoriteGifs`

Fetch the account's favourite GIFs; [`Event::FavoriteGifs`] follows,
after [`Event::DiscordEmojis`], from the same settings.

## `DiscordCommand::PlacesUsed`

Fetch which servers and channels the account used, and when, as
Discord's clients count them; [`Event::PlacesUsed`] follows.

## `DiscordCommand::SetFavoriteGifs`

Keep these as the account's favourite GIFs, in place of the old.

## `DiscordCommand::SetFavoriteEmojis`

Keep these as the account's favourite emoji, in place of the old: each
a custom emoji's id or a Unicode emoji's Discord name.

## `DiscordCommand::GifPicture`

Download a GIF's picture and decode it to fit `width` by `height`;
[`Event::GifPicture`] follows. A favourite's comes from a thumbnail
kept on disk, made the first time.

## `DiscordCommand::StickerPacks`

Discord's default sticker packs, as its own client offers them;
[`Event::StickerPacks`] follows, and [`Event::KeptStickerPacks`] first
when SelixyYap kept them.

## `DiscordCommand::StickerPicture`

Download a sticker's picture and decode it for the picker's tile, a
Lottie one drawn as it animates; [`Event::StickerPicture`] follows.

## `DiscordCommand::SendSticker`

Post sticker `id` in `room` as a message of its own, as Discord's
client does; the gateway shows it.

## `DiscordCommand::RoleMembers`

The members of a Discord role in the room's server, as far as they're known;
[`Event::RoleMembers`] follows.

## `DiscordCommand::SearchMembers`

Look for the room's members whose names start with `query`, beyond those
listed; they arrive as [`Event::MemberMatches`]. Only Discord servers need it.

## `DiscordCommand::AnswerRequest`

Accept a Discord message request, or ignore it.

## `DiscordCommand::DeclineCall`

Decline a Discord DM call ringing this account.

## `DiscordCommand::Friend`

Send a Discord user a friend request or accept theirs, or with
`add` false, ignore theirs or cancel this account's.

## `DiscordCommand::AddFriend`

Send a friend request to whoever has this Discord username;
[`Event::FriendAdded`] follows.

## `DiscordCommand::Relationship`

Change how this account stands with a Discord user, from `location`
in Discord's client, such as "ContextMenu"; ignoring sends none. The
lists change when Discord confirms it; a failure comes back as
[`Event::Error`].

## `DiscordCommand::Note`

Fetch this account's note on a Discord user; [`Event::Note`] follows.

## `DiscordCommand::SetNote`

Set this account's note on a Discord user, or the nickname it gives a
friend; empty clears it. [`Event::PersonSaved`] follows.

## `DiscordCommand::OpenThread`

Learn of a Discord thread, by room id, so it lists while it's open,
in place of the open room or `beside` it: Discord tells a user
account only of the threads it's in. [`Event::ThreadOpened`] follows.

## `DiscordCommand::CloseDm`

Close a Discord DM; the DM list changes when Discord confirms it.
