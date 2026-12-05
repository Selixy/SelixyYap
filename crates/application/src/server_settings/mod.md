# `mod.rs`

A Discord server's settings, as Discord's client shows them: a page for
each part of the server, listed by what this account may change. Only
the open page's settings are held, from when it opens to when it
closes. Each page edits a draft against what Discord has; once the draft
differs, Discord's bar offers to reset or save it, and leaving the page
waits until one is chosen. See "Server settings" in docs/discord/server-settings.md.

## `ServerSettings`

The settings of a Discord server, while they're open.

## `ServerSettings::server`

The server's id.

## `ServerSettings::page`

What the page shows; none while Discord sends it.

## `ServerSettings::reading`

A picture being read for the page.

## `ServerSettings::saving`

Discord is taking the changes.

## `ServerSettings::nudge`

How many times leaving was refused for unsaved changes: the bar
shakes each time, as Discord's does.

## `ServerSettings::ownership`

Delete Server's or Transfer Ownership's dialog, while open.

## `Page`

A page of the settings, holding what Discord has and the draft.

## `SettingsToggle`

A switch of a settings page: one of Engagement's system messages, by
its bit, or Boost Perks' progress bar.

## `SettingsChoice`

A choice from a settings page's lists.

## `SettingsChoice::SystemChannel`

A text channel by its Discord id, or none.

## `SettingsChoice::Notifications`

0 for all messages, 1 for only mentions.

## `SettingsChoice::AfkChannel`

A voice channel by its Discord id, or none.

## `SettingsChoice::AfkTimeout`

Seconds, one of [`AFK_TIMEOUTS`].

## `SettingsChoice::Safety`

Safety Setup's, saved as it's made.

## `ServerSettings::loading`

Waiting for Discord to send the page.

## `ServerSettings::changed`

Whether the draft differs from what Discord has.

## `ServerSettings::change`

What saving would change.

## `ServerSettings::immediate`

Whether the page saves each change as it's made, without the bar.

## `ServerSettings::problem`

Why the draft can't be saved as it is.

## `ServerSettings::ready`

Whether the draft may be saved: it has no problem, and no picture is
being read.

## `Application::settings_sections`

The pages of a Discord server's settings this account may open, in
the order the sidebar lists them.

## `Application::open_server_settings`

Opens a Discord server's settings, by its server id or one of its
channels' room ids, at their first page.

## `Application::server_settings_section`

Goes to another page, unless the draft has changes, which the bar
asks to reset or save first.

## `Application::close_server_settings`

Closes the settings, unless the draft has changes.

## `Application::audit_log_input`

Something done on Audit Log.

## `Application::audit_log_loaded`

The audit log page asked for, unless another was asked for since.

## `Application::write_server_setting`

Changes a text of the page's draft.

## `Application::toggle_server_setting`

Flips a switch of the page's draft.

## `Application::choose_server_setting`

Takes a choice from one of the page's lists; Safety Setup's goes
to Discord at once.

## `Application::mfa_rule`

Who may change whether a server's moderators need two-factor
authentication: its owner, with it on.

## `Application::choose_safety`

Sends a choice on Safety Setup, which shows while Discord takes it.

## `Application::ban_input`

Something done on Bans.

## `Application::bans_page`

The open Bans, if it's this server's.

## `Application::server_ban`

A ban made or lifted, for an open Bans.

## `Application::settings_rules`

What this account may do on the open settings' Roles.

## `Application::editable_page`

The open page, unless Discord is taking its changes.

## `Application::pick_server_picture`

Reads a picture chosen for the server: its icon on Server Profile,
its banner or invite background on Boost Perks, once its level
unlocks it.

## `Application::remove_server_picture`

Removes the server's icon, banner or invite background, as the
pages' Remove buttons do.

## `Application::undo_server_settings`

Puts back what Discord has, as the bar's Reset does.

## `Application::save_server_settings`

Sends what changed, as the bar's Save Changes does.

## `Application::server_settings_saved`

Discord took the changes, giving the page as it now stands, or
refused them; the draft stays to try again.

## `Application::server_settings_changed`

A server's settings changed elsewhere, or by this account's save:
the open page takes what its draft didn't change.
