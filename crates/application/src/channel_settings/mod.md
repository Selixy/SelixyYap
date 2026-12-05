# `mod.rs`

A Discord channel's or category's settings, as Discord's client shows
them over the window: Overview, its name and, for a text channel, its
topic, slowmode and age restriction; and Permissions, its overwrites,
which allow or deny each permission to a role or member there. Each page
edits a draft against what Discord has, with Discord's unsaved changes
bar, as server settings do. See "Channel settings" in docs/discord/server-settings.md.

## `MANAGE_ROLES`

The bit of Manage Permissions, which a channel's overwrites call
Discord's Manage Roles.

## `ChannelSection`

A page of a channel's settings.

## `ChannelSettingsScreen`

A Discord channel's or category's settings, while they're open.

## `ChannelSettingsScreen::room`

Its room id.

## `ChannelSettingsScreen::server`

The server's id.

## `ChannelSettingsScreen::overview`

Overview's settings as Discord has them, and the draft; none while
Discord sends a text channel's.

## `ChannelSettingsScreen::saving`

Discord is taking a change.

## `ChannelSettingsScreen::nudge`

How many times leaving was refused for unsaved changes.

## `ChannelInput`

What a channel's settings were given.

## `ChannelInput::Name`

Overview's fields: the name, topic, slowmode in seconds, and age
restriction.

## `ChannelInput::Select`

Shows a role's or member's overwrite, by its id.

## `ChannelInput::Set`

Sets a permission, by its bit number, in the shown overwrite.

## `ChannelInput::Private`

Makes the channel private, or not.

## `ChannelInput::Adding`

Opens the picker of roles and members to add, or closes it.

## `ChannelInput::FindMembers`

Members whose names start with this, for the picker.

## `ChannelInput::Add`

Adds a role, or a member with their name, at once.

## `ChannelInput::Remove`

Asks before taking the shown overwrite off.

## `ChannelInput::Sync`

Asks before giving the channel its category's overwrites.

## `ChannelInput::Delete`

Delete Channel, last in the sidebar: closes the settings and asks
to delete the channel, as Discord's does.

## `ChannelSettingsScreen::changed`

Whether a page's draft differs from what Discord has.

## `ChannelSettingsScreen::overview_change`

Overview's draft, cleaned up as Discord would take it, if it changed.

## `ChannelSettingsScreen::problem`

Why Overview's draft can't be saved as it is.

## `ChannelSettingsScreen::ready`

Whether the draft may be saved.

## `channel_name`

A channel's name as Discord keeps it: trimmed, and for a text channel
lowercase with dashes for spaces.

## `Application::channel_sections`

The pages of a channel's settings this account may open.

## `Application::open_channel_settings`

Opens a Discord channel's or category's settings from its menu, at
their first page.

## `Application::channel_kind`

What a room is: a text or voice channel, or a category.

## `Application::channel_title`

A channel's or category's name, as the sidebar lists it.

## `Application::everyone_of`

The Discord id of @everyone in the server a room is in: the server's.

## `Application::snapshot_overwrites`

A channel's or category's overwrites, as the latest snapshot has
them; none for one it doesn't know.

## `Application::overwrite_rules`

What this account may change in a channel's overwrites, as Discord's
client works it out.

## `Application::keeps`

Whether this account could still do what `bit` allows in a channel
with `overwrites`; Discord's client refuses a change after which it
couldn't.

## `Application::overwrite_name`

The name an overwrite goes by: its role's, or its member's.

## `Application::listed_overwrites`

The channel's overwrites as Channel Permissions lists them:
@everyone's first, then roles' highest first, then members' by name.

## `Application::sync_category`

The category a channel is in, if this account may change the
category's permissions too, as Discord's sync notice needs: its room
id and name.

## `Application::synced`

Whether a channel's overwrites match its category's, as Discord
calls a channel synced; one that changes nothing, as Sync Now gives
@everyone, doesn't count.

## `Application::same_overwrites`

Whether two channels' or categories' overwrites match, by their room
ids, as [`Self::synced`] compares them.

## `Application::may_delete_channel`

Whether channel settings show Delete Channel: as the channel's menu
offers it.

## `Application::save_channel_settings`

Saves the open page's draft: Overview's fields, or the overwrites
changed, one at a time.

## `Application::channel_settings_loaded`

Takes a text channel's settings for Overview, if they're open.

## `Application::channel_settings_saved`

Takes Discord's answer to Overview's save, if it was the settings
that saved. Whether it was.

## `Application::overwrite_candidates`

Takes members the picker found, if it's still asking for them.
Whether it was.
