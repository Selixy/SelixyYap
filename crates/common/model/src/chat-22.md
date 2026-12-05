# `chat.rs` (22)

## `Event::Wishlist`

The wishlist [`DiscordCommand::Wishlist`] asked for, as it turned out.

## `Event::ProfileBoard`

The board [`DiscordCommand::ProfileBoard`] named, with what Discord
didn't say left as it was.

## `Event::ProfileRecent`

What [`DiscordCommand::ProfileRecent`] found; nothing if Discord didn't say.

## `Event::KeptProfile`

The profile SelixyYap kept of someone [`DiscordCommand::Profile`] asked
for, to show until [`Event::Profile`] comes.

## `Event::Discord`

Discord's servers, voice channels and who is in them.

## `Event::Video`

The video [`Command::PlayVideo`] plays, as it changes; none once it stops.

## `Event::VoiceMessage`

The voice message [`Command::PlayVoiceMessage`] plays, as it
changes; none once it stops.

## `Event::Image`

An image [`Command::ViewImage`] asked for, or why it can't show.

## `Event::Notify`

A new message to notify the person of.

## `Event::RoleMembers`

A role's name, colour and the members known to have it.

## `Event::People`

People to start a DM with, from Discord.

## `Event::DmStarted`

The DM [`Command::StartDm`] asked for, by room id, or why it couldn't start.

## `Event::ThreadOpened`

Whether [`DiscordCommand::OpenThread`] learned of the thread, which
lists once the next snapshot comes, or why not.

## `Event::FriendAdded`

Whether [`DiscordCommand::AddFriend`]'s request went: to whom, or why not.

## `Event::Note`

[`DiscordCommand::Note`]'s note, empty for none, or why it didn't come.

## `Event::PersonSaved`

Whether [`DiscordCommand::SetNote`] or [`DiscordCommand::SetNickname`]
saved it, or why not.

## `Event::CustomStatusSet`

Whether [`DiscordCommand::SetCustomStatus`] changed it, or why not.

## `Event::StatusSet`

Whether [`DiscordCommand::SetStatus`] changed it, or why not.

## `Event::ShowGameSet`

Whether [`DiscordCommand::ShowGame`] changed it, or why not.

## `Event::DisplaySet`

Whether [`DiscordCommand::Display`] changed it, or why not.

## `Event::StreamPreviewsSet`

Whether [`DiscordCommand::StreamPreviews`] changed it, or why not.

## `Event::DeveloperModeSet`

Whether [`DiscordCommand::DeveloperMode`] changed it, or why not.

## `Event::PrivacySet`

Whether [`DiscordCommand::Privacy`] changed it, or why not.

## `Event::SoundboardVolumeSet`

Whether [`DiscordCommand::SoundboardVolume`] changed it, or why not.

## `Event::AfkTimeoutSet`

Whether [`DiscordCommand::AfkTimeout`] changed it, or why not.

## `Event::ClientThemeSet`

Whether [`DiscordCommand::SetClientTheme`] changed it, or why not.

## `Event::SoundCatalog`

[`DiscordCommand::SoundCatalog`]'s sounds, in groups as the
soundboard shows them, or why they didn't come.

## `Event::JoinSoundSet`

Whether [`DiscordCommand::SetJoinSound`] changed it, or why not.

## `Event::DiscordUnlinked`

[`DiscordCommand::Unlink`] forgot the account.

## `Event::DiscordSwitched`

The Discord session ended and another saved account's starts; what
was shown of the one before goes.

## `Event::DiscordAccounts`

The Discord accounts saved on this device, five at most, and the
active one.

## `Event::Pins`

[`DiscordCommand::Pins`]'s messages, the latest pinned first, or why
they didn't come.

## `Event::ThreadStarted`

[`DiscordCommand::StartThread`]'s thread, by room id, in the channel
`room`, or why it didn't start.

## `Event::ForumPosted`

[`DiscordCommand::PostInForum`]'s post, by room id, in the forum
`room`, or why it wasn't made.

## `Event::Threads`

[`DiscordCommand::Threads`]'s page, and whether Discord has more
after it, or why it didn't come.

## `Event::starters`

In a forum, its posts' first messages.

## `Event::Posts`

[`DiscordCommand::Posts`]'s first messages in the forum `room`, or
why they didn't come.

## `Event::Found`

What [`DiscordCommand::Search`] found: a page of messages, the newest
first, and how many in all; or why it couldn't search.

## `Event::Topic`

The open Discord channel's topic, when it opens and when it changes;
none when it has none.

## `Event::GroupChanged`

The group [`DiscordCommand::AddToGroup`] made or added to, by room id,
or why it couldn't.

## `Event::ChannelLoaded`

A Discord channel's settings [`DiscordCommand::ChannelSettings`]
asked for, by its room id, or why they didn't come.

## `Event::ChannelSaved`

Whether Discord made, changed or deleted the channel a dialog asked
it to: the room id of one it made, or why it didn't.

## `Event::OverwritesChanged`

Whether Discord took a [`DiscordCommand::ChangeOverwrites`], or why
not.

## `Event::OverwriteNames`

The members [`DiscordCommand::OverwriteNames`] asked about, named.

## `Event::OwnProfile`

This account's profile in a Discord server, by its server id, or
its main profile, as [`DiscordCommand::OwnProfile`] asked, or why
Discord didn't give it.

## `Event::ProfilePicture`

The picture [`DiscordCommand::ProfilePicture`] read, from `path`, or
why it can't be one.
