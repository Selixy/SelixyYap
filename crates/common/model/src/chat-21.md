# `chat.rs` (21)

## `ProfileChange::theme`

The main profile's two theme colours, `None` for none.

## `ProfileChange::name_style`

The main profile's name style, `None` for none.

## `ProfileChange::primary_server`

The server whose tag the main profile wears, `None` for no tag.

## `RelationshipChange`

A change to how the Discord account stands with someone.

## `RelationshipChange::Ignore`

Discord hides an ignored user's messages and quiets their DMs, and
doesn't tell them.

## `MemberChange`

A change to a member of a Discord server, which their server's
permissions and role hierarchy allow; see
`application::Application::member_choices`.

## `MemberChange::Nickname`

Their nickname in the server; empty resets it.

## `MemberChange::Role`

Give them a role, or take it away.

## `MemberChange::Timeout`

Time them out until then, in Unix milliseconds, or with none end
their timeout. The reason goes to the server's audit log.

## `MemberChange::Ban`

Ban them, deleting what they wrote in the last `delete_seconds`.

## `MemberChange::ServerMute`

Mute or deafen them in the server's voice channels, or undo it.

## `MemberChange::Move`

Move them to another voice channel of the server, by its room id,
or with none disconnect them from voice.

## `Muting`

How long a Discord DM, server, channel or category stays muted.

## `Muting::Always`

Until it's unmuted.

## `ForwardFailure`

What fell short of a forward to one conversation.

## `ForwardFailure::Forward`

The message wasn't forwarded there, and why.

## `ForwardFailure::Note`

It was, but the message added to it wasn't sent, and why.

## `Event::InteractionModal`

A bot answered an interaction with a form, as Discord sent it, with
the interaction's `nonce`.

## `Event::InteractionFailed`

Discord or the bot refused the interaction with this nonce, and why,
in words to show.

## `Event::InteractionSucceeded`

The bot answered the interaction with this nonce.

## `Event::InteractionSettled`

Discord took the interaction with this nonce but said nothing more of
it in time, as across a reconnect.

## `Event::InteractionCreated`

Discord passed the interaction with this nonce to its app, which gave
it `id`: the answer's message names it in `interaction_metadata`
([`ChatMessage::interaction`]), which ends a command's "Sending
command…" row.

## `Event::CommandIndex`

The commands of `room`'s indexes, its server's or DM's merged with
the account's own, or why they couldn't be fetched. Which of them
the person may use there is `Application::slash_commands`'s to say.

## `Event::CommandIndexChanged`

A server's command index is out of date, and those of the DMs with
its bots, or with none every index: the next use asks again.

## `Event::AutocompleteChoices`

An app's choices for the option being typed, for the autocomplete
with this nonce, the newest, as Discord sent them: `{name, value}`
each.

## `Event::GifCategories`

The GIF picker's home, or why it couldn't load.

## `Event::Gifs`

GIFs for a search, or with `None` those trending, or why not.

## `Event::FavoriteGifs`

The account's favourite GIFs, all of them, as fetched or as another
client changed them; or why they couldn't be fetched.

## `Event::KeptFavoriteGifs`

The favourite GIFs as SelixyYap last saw them, to show until Discord's
come.

## `Event::PlacesUsed`

The Discord servers and channels the account used, by id, as fetched
or as another client counted them; or why they couldn't be fetched.

## `Event::DiscordEmojis`

The account's favourite emoji and the emoji it uses, as fetched or as
another client changed them.

## `Event::GifPicture`

A GIF's picture, or none when it failed.

## `Event::StickerPacks`

Discord's default sticker packs, or why they couldn't be fetched.

## `Event::KeptStickerPacks`

The default sticker packs SelixyYap kept, to show until Discord's come.

## `Event::StickerPicture`

A sticker's picture for the picker's tile, or none when it failed.

## `Event::StickerSent`

A sticker was sent, or why it couldn't be.

## `Event::Profile`

A profile [`DiscordCommand::Profile`] asked for, or why Discord didn't give it.

## `Event::BadgeLevels`

The badges of a profile [`Event::Profile`] brought, now with the levels
their tooltips show, which Discord answers after the profile.

## `Event::ProfileEffect`

The layers of a profile effect a [`Profile::effect`] names.

## `Event::ProfileFrame`

The frame of `user`'s profile, its layers and measures, which the shop
described after [`Event::Profile`] came.

## `Event::ActivityFeed`

The Activity panel's feed, in Discord's order; empty if it can't be had.

## `Event::ActivityFeedDue`

It's time to ask for the Activity panel's feed again.

## `Event::ActivityPeople`

The answer to [`DiscordCommand::ActivityPeople`].
