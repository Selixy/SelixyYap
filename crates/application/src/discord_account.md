# `discord_account.rs`

The linked Discord account: its friends and requests, linking, the custom status, and what its snapshots list.

## `Application::show_panel_profile`

Keeps the profile beside a one-to-one DM to the open DM's other
person, fetching the rest of a Discord profile once per person.

## `Application::mark_discord_read`

Reading the newest messages of an unread Discord channel reads it,
as Discord's client does: once they're in view with the window in
front, and the "New" divider is placed, so the view isn't about to
jump to it, and Mark Unread didn't mark it unread since it opened. A
forum reads on showing it. Matrix rooms are read in the backend.

## `Application::linking`

How linking a Discord account goes, from [`Effect::LinkDiscord`].

## `Application::save_status`

Sends the custom status to Discord from its dialog.

## `Application::status_emoji`

The custom emoji for a status, by its `:name:` or its `name:id` key,
which only Nitro may use.

## `Application::ask_person`

Opens a dialog about a Discord user, from their DM's menu, their
menu as a server member or their profile's, which `location` names,
fetching the note it shows. A server's own dialogs open through
[`Self::ask_member`].

## `Application::answer_person`

Carries out what the person dialog asks for: saving the note or
nickname written, unfriending or blocking, or a member's change with
its reason.

## `Application::show_snapshot`

Shows what a Discord snapshot says about the account and its lists.

## `Application::prefetch_server_icons`

Fetches every server's icon into the disk cache ahead of the sticker
and emoji pickers, whose rails show them all: each is a small picture,
and asking for them as a picker opens leaves the rail blank meanwhile.

## `Application::prefetch_emoji`

Warms the account's custom emoji cache even if avatars or some emoji
were cached already. The URL set shared with the picker also catches
emoji added by a later snapshot without queuing the old ones again.

## `Application::forget_discord`

Forgets the Discord account after it was unlinked.
