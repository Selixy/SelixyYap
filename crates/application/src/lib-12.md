# `lib.rs` (12)

## `Action::OpenProfileTab`

A tab of the full profile opened.

## `Action::LoadOwnProfile`

The account's card opened: ask for its own profile, which it draws from.

## `Action::ChooseServerTag`

Pick the server whose tag to wear in the profile editor; empty for none.

## `Action::ChooseNameStyle`

Set the name style from its window; colours are hex, joined by commas.

## `Action::OpenWishlist`

The profile editor's wishlist tab opened.

## `Action::SetCosmetics`

Which cosmetics show, from Settings → Appearance → Profiles. What's
shown loses what's turned off at once; what's turned on shows as its
pictures arrive, and a profile's effect once the profile is fetched
again.

## `Action::SyncDiscordReads`

Mark Discord channels read on Discord when reading them in SelixyYap.

## `Action::AnswerRequest`

Accept the selected Discord message request, or ignore it.

## `Action::ShowProfile`

Show the profile of a member of the selected room, as a card beside
the member list or large.

## `Action::PreviewServer`

Ask Discord what a server's card shows, for the card an emoji of it
opens: how many of its members are online, and whether Discover lists
it. Nothing is asked twice for the same server.

## `Action::OpenServerTag`

A server tag's card opened, by the id of the server the tag is from:
ask Discord for the server's profile, which it gives again from what
it fetched in the last few minutes.

## `Action::ShowDmProfile`

Show the profile of the other person in a one-to-one DM, large.

## `Action::ShowFriendProfile`

Show the profile of a friend a profile lists as mutual, by Discord
user id: as a card, or large.

## `Action::EnlargeProfile`

Show the open profile card large.

## `Action::ShowRole`

Show the members of a role mentioned in a message, or stop.

## `Effect`

An adapter executes these effects with the shared backend, then applies its events.

## `Effect::Notify`

Notify the person of a new message, if they aren't looking at SelixyYap.

## `Effect::Sound`

Play one of SelixyYap's sounds, as the person set them.

## `Effect::ListDevices`

List the system's audio devices for the preview, then report them
through [`Application::preview_devices`].

## `Effect::LinkDiscord`

Link a Discord account by QR code, with `selixyyap_model::discord_link::run`,
reporting through `Application::linking`; this replaces any linking
under way. The same with a pasted token. Stop linking.

## `Effect::OpenPage`

Open this web page in the browser.

## `Effect::CopyPicture`

Put this picture, a file as it was downloaded, on the clipboard.

## `Effect::PreviewCamera`

Film for a preview call with the camera with this id, or the first,
into this feed; or stop filming.

## `TimelineArc`

A timeline as the app state holds it, sharing its messages.

## `DiscordEmojiLists`

The Discord account's emoji, as the picker lists them: custom emoji's ids
and Unicode emoji's Discord names.

## `DiscordEmojiLists::favorites`

In the order the account favourited them.

## `DiscordEmojiLists::frequent`

Those it uses in messages and those it reacts with, as its clients rank
them when they came, the most used lately first.

## `Application::archive_sent`

Whether the archived servers of this device were sent to Discord's
archive folder.

## `Application::matrix_rooms`

The lists from Matrix; `state` shows them with Discord's.

## `Application::bridge_rooms`

The other messengers' conversations, which the DM list shows beside
Discord's.

## `Application::bridge_servers`

The large groups among them, each a server of one channel.

## `Application::discord_index`

Discord's lists, made from `discord`.

## `Application::reaction_uses`

How often this device added each reaction.

How often this device added each reaction, for an adapter to keep across runs.

## `Application::requested_pictures`

Pictures asked for once; they aren't asked for again. With no account
signed in, nothing is asked for and nothing is noted: no backend could
fetch them, and the window asks again for every picture still missing,
so the sign-in page's avatars come once a session runs.

## `Application::let_go_emoji`

Custom emoji pictures the picker asked for and let go of before they
came: their downloads were called off, and one that comes all the same
isn't kept.

## `Application::effect_pictures`

The profile cards' own large pictures in `AppState::pictures`: their
effects', frames' and moving banners'.

## `Application::forwards`

Forwards sent, until each conversation they went to answers.

## `Application::with_blocked`

The selected room's timeline with the blocked messages
[`AppState::hide_blocked`] left out, to show them again.
Kept with the timeline shown from it, so it's used only while that
still shows.

## `Application::pictured_timeline`

The timeline whose pictures were asked for, so an unchanged one isn't
gone through again.

## `Application::pictures_kept`

How many pictures other than custom emoji were kept the last time
those off screen went.

## `Application::emoji_pictures`

How many of the pictures kept are custom emoji, which stay.

## `Application::emoji_prefetched`

Custom emoji pictures queued for the disk cache this session. Shared by
startup and the picker, so neither repeats the other's work, and emoji
added by a later snapshot are fetched too.
