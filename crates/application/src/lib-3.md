# `lib.rs` (3)

## `AppState::discord_friends`

Its friends, by user id, and friend requests waiting for an answer.

## `AppState::discord_blocked`

Those it blocked, by name, and those it ignores, by user id.

## `AppState::discord_names`

Who is who, as the Discord service knows them.

## `AppState::pinned`

DMs pinned to the top of the DM list on this device, by room id, the
first pinned first.

## `AppState::archived`

The servers, channels and DMs archived on this device, by id, which
`layout.json` keeps; a messenger that keeps the archive on its account
(`Network::syncs_archive`) has it in its rooms instead. See `archives.rs`.

## `AppState::archive_folder`

The id of the server folder that holds the archived Discord servers,
which `layout.json` keeps. See `archive_folder.rs`.

## `AppState::group_places`

Where the large groups of other messengers sit on the rail, by room
id, and which messages of each notify; kept on this device by the
window (`layout.json`). See `group_servers`.

## `AppState::invite`

The invite dialog of a Discord server or channel, while it's open.

## `AppState::join`

Join a Server, while it's open.

## `AppState::oauth`

The application a clicked authorization link opened, while its
dialog is open.

## `AppState::scheduled_event`

The scheduled event a clicked event link opened, while its
dialog is open.

## `AppState::gift`

The gift a clicked gift link opened, while its dialog is open.

## `AppState::redeeming_gifts`

The codes of the gifts being redeemed, until Discord answers, so a
dialog closed and opened again meanwhile shows the answer.

## `AppState::channel_dialog`

The dialog that makes, changes or deletes a Discord channel or
category, while it's open.

## `AppState::leave`

Asks before leaving a Discord server or group DM, while it's open.

## `AppState::move_sync`

Asks whether a channel dragged into a category takes its
permissions, while it's open.

## `AppState::profile_editor`

The editor of this account's Discord profile, its main one or one
server's, while it's open; its pictures go when it closes.

## `AppState::profile_editor_changes`

Counts changes to [`Self::profile_editor`], its opening and closing
too, so a client can tell when what it made of it is out of date.

## `AppState::server_settings`

A Discord server's settings, while they're open: the open page's,
and only while it is.

## `AppState::channel_settings`

A Discord channel's or category's settings, while they're open.

## `AppState::mfa`

Requests Discord holds back for two-factor authentication, the
first one's prompt showing.

## `AppState::friends`

The same friends by name, as the friends list shows them.

## `AppState::custom_status`

The Discord account's custom status, while it lasts.

## `AppState::discord_show_game`

Whether the Discord account shares the game it plays, and the game
it shows.

## `AppState::discord_display`

How things show on the Discord account, with a change made at once,
and as Discord last said, which a refusal goes back to.

## `AppState::stream_previews_disabled`

Whether the Discord account's settings leave out the previews of
its streams, for every client.

## `AppState::discord_developer_mode`

Whether the Discord account's settings turn Developer Mode on, once
Discord has said.

## `AppState::discord_privacy`

The Discord account's privacy settings, as the settings pages show them.

## `AppState::discord_activities`

What the Discord account shows it's doing, on this device and its
others, as its own profile shows it.

## `AppState::soundboard_volume`

How loud the Discord account's soundboard plays, as Discord keeps
it: from 0 to 100, on its slider's curve.

## `AppState::discord_afk_timeout`

How long, in seconds, nobody uses a client before the Discord
account's notifications go to its phone, as Discord keeps it.

## `AppState::client_theme_shown`

The client theme the window shows in place of the account's: a
gradient being previewed or just chosen, `Some(None)` for none. It
stays until the account's settings say the same, or Settings drop it.

## `AppState::discord_standard_theme`

The standard theme the Discord account's settings choose.

## `AppState::discord_standard_pending`

The standard theme just chosen, until the account's settings say it.

## `AppState::join_sounds`

The Discord account's join sounds: each one's server, none for
every server without its own, then its sound's id and its sound's
own server.

## `AppState::sound_catalog`

Every sound a join sound may be, once Settings asked for them.

## `AppState::discord_linked`

A Discord account is linked on this device, whether or not it's
connected, and linking one, while that's under way.

## `AppState::bridges`

Where each of the other messengers stands, once it has been linked or
linking started; see [`selixyyap_model::bridges`].

## `AppState::bridge_warning`

The messenger whose linking waits for the person to accept the risk.

## `AppState::bridge_resync`

The messengers whose conversations are being loaded again.

## `AppState::media_trusted`

The messengers' conversations whose files download by themselves.

## `AppState::dm_screen`

A screen of the DM list open in place of a conversation.
