# `chat.rs` (17)

## `DiscordCommand::OverwriteNames`

The names of members a channel's overwrites are for, by their user
ids; [`Event::OverwriteNames`] follows.

## `DiscordCommand::LeaveServer`

Leave a Discord server, by its server id; [`Event::Left`] follows.

## `DiscordCommand::LeaveGroup`

Leave a Discord group DM, by its room id, telling its other members
or not; [`Event::Left`] follows, and its CHANNEL_DELETE takes it out
of the DM list.

## `DiscordCommand::DeleteServer`

Delete a Discord server this account owns, confirming with
two-factor authentication if Discord asks; [`Event::ServerDeleted`]
follows.

## `DiscordCommand::TransferServer`

Give a Discord server this account owns to a member, by user id,
with the code Discord emailed or none, confirming with two-factor
authentication if Discord asks; [`Event::ServerTransferred`]
follows.

## `DiscordCommand::SendServerPincode`

Have Discord email the code that gives a server away;
[`Event::ServerPincodeSent`] follows.

## `DiscordCommand::SetCustomStatus`

Set the Discord custom status, or clear it with `None`;
[`Event::CustomStatusSet`] follows.

## `DiscordCommand::SetStatus`

Set the Discord status: `online`, `idle`, `dnd` or `invisible`;
[`Event::StatusSet`] follows.

## `DiscordCommand::ShowGame`

Share the game the Discord account plays, or stop;
[`Event::ShowGameSet`] follows.

## `DiscordCommand::Display`

Change how things show on the Discord account, as its settings keep
it; [`Event::DisplaySet`] follows.

## `DiscordCommand::StreamPreviews`

Show others a preview of the account's streams, or stop;
[`Event::StreamPreviewsSet`] follows.

## `DiscordCommand::DeveloperMode`

Turn the Discord account's Developer Mode on or off;
[`Event::DeveloperModeSet`] follows.

## `DiscordCommand::Privacy`

Change the account's privacy settings: who may message it, send it
friend requests, and where it shares its activity;
[`Event::PrivacySet`] follows.

## `DiscordCommand::SoundboardVolume`

Set how loud the soundboard plays, as Discord keeps it, from 0 to
100; [`Event::SoundboardVolumeSet`] follows.

## `DiscordCommand::AfkTimeout`

Set how long, in seconds, nobody uses a client before Discord sends
the account's notifications to its phone;
[`Event::AfkTimeoutSet`] follows.

## `DiscordCommand::SetClientTheme`

Set the account's standard theme and its client theme, a gradient or
none, for every device it is on; [`Event::ClientThemeSet`] follows.

## `DiscordCommand::SoundCatalog`

List every sound the account may join calls with;
[`Event::SoundCatalog`] follows.

## `DiscordCommand::SetJoinSound`

Set the sound that plays as the account joins a voice channel of
`server`, or of every server without one of its own, or take it
away; `sound` is its id and its own server's, none for Discord's
own. [`Event::JoinSoundSet`] follows.

## `DiscordCommand::Inactive`

Nobody has used SelixyYap since then, in Unix milliseconds, or someone is
using it again; Discord goes AFK, and idle if `show_idle`, as its web
client does.

## `DiscordCommand::Start`

Connect the Discord account that was just linked.

## `DiscordCommand::Unlink`

Forget the linked Discord account on this device, ending its session
on Discord; [`Event::DiscordUnlinked`] follows, or
[`Event::DiscordSwitched`] when another saved account takes over.

## `DiscordCommand::SwitchAccount`

Ends the Discord session without signing out, makes this saved account
the active one (or, with none, the one just added), moves to its data
folder and connects it; [`Event::DiscordSwitched`] follows.

## `DiscordCommand::ForgetAccount`

Signs a saved account that isn't the active one out of Discord and
forgets its login on this device.

## `DiscordCommand::NameAccount`

The active account's name and avatar, kept with it for the account
switcher.

## `DiscordCommand::Member`

Change a member of a Discord server, by its server id; a nickname,
a timeout, a kick or a ban answers with [`Event::PersonSaved`], and
a role with [`Event::Error`] when it fails.

## `DiscordCommand::Profile`

Fetch a Discord user's profile, as a member of a room's server or as
the other person in a DM. It comes back as [`Event::Profile`], and
the effect it names as [`Event::ProfileEffect`] when `effect` asks
for it; without, the shop isn't asked what the effect is made of.
Its frame comes with it, or as [`Event::ProfileFrame`] the first time,
when `frame` asks for it.

## `DiscordCommand::Pictures`

Download server icons and avatars by address. Each that arrives comes
back as [`Event::Picture`]; one that fails doesn't.

## `DiscordCommand::CancelPictures`

Calls off the downloads of these pictures, asked for with
[`DiscordCommand::Pictures`], that haven't come yet: nothing will show
them.

## `DiscordCommand::Wishlist`

A Discord wishlist by its id; [`Event::Wishlist`] follows.

## `DiscordCommand::ProfileBoard`

Name the games and applications on someone's board, read-only;
[`Event::ProfileBoard`] follows.

## `DiscordCommand::ProfileRecent`

What someone did lately, read-only; [`Event::ProfileRecent`] follows.

## `DiscordCommand::OwnProfile`

This account's profile for its editor: in a Discord server, by its
server id, or its main profile; [`Event::OwnProfile`] follows.

## `DiscordCommand::ProfilePicture`

Read the picture at `path` for a profile, as Discord takes it, with
a preview; [`Event::ProfilePicture`] follows.

## `DiscordCommand::SaveProfile`

Change this account's profile in a Discord server, by its server
id, or its main profile; [`Event::ProfileSaved`] follows.

## `DiscordCommand::FinishMfa`

Confirm a request Discord held back for two-factor authentication,
by its prompt's id, with a code, password or backup code;
[`Event::MfaFinished`] follows, and the request goes again.

## `DiscordCommand::TextMfa`

Have Discord text a code for a prompt; [`Event::MfaTexted`] follows.

## `DiscordCommand::CancelMfa`

Give up on a prompt; the request waiting on it fails.

## `DiscordCommand::ServerSettings`

A page of a Discord server's settings, by its server id, as it
opens; [`Event::ServerSettingsLoaded`] follows.

## `DiscordCommand::ServerPicture`

Read the picture at `path` for a server, as Discord takes it, with a
preview; [`Event::ServerPicture`] follows.

## `DiscordCommand::SaveServerSettings`

Save what changed on a page of a Discord server's settings;
[`Event::ServerSettingsSaved`] follows.
