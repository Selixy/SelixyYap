# `service.rs` (7)

## `Discord::pause_server`

Pauses invites and DMs for `hours`, or resumes them; gives back when
each pause ends, in Unix seconds.

## `Discord::set_mfa_level`

Sets whether a server's moderators need two-factor authentication,
giving the server's settings as they then stand.

## `Discord::delete_guild`

Deletes a server, as its owner.

## `Discord::transfer_guild`

Gives a server to another member, as its owner: with the code
Discord emailed, or none when two-factor authentication confirms
it.

## `Discord::send_guild_pincode`

Has Discord email this account the code that gives a server away.

## `Discord::roles_page`

What Roles shows: the server's roles in full and how many members
hold each.

## `Discord::role_member_counts`

How many members hold each role, by role id.

## `Discord::save_roles`

Moves roles to new positions, as `(id, position)`, then changes one
role with `body`'s fields, as Roles' Save Changes does, in that
order. GUILD_ROLE_UPDATE follows each.

## `Discord::create_role`

Makes a role with `body`'s fields, giving its id; GUILD_ROLE_CREATE
follows.

## `Discord::delete_role`

Deletes a role; GUILD_ROLE_DELETE follows.

## `Discord::role_members`

Up to 100 members holding a role, by id, whose names, avatars and
roles are known once this answers.

## `Discord::add_role_members`

Gives a role to these members at once.

## `Discord::remove_role_member`

Takes a role from a member, as Manage Members does: by setting the
member's other roles.
Their roles must be known, or the rest would go too.

## `Discord::save_main_profile`

Changes this account's main profile as Discord's client does:
`user`'s fields, its display name, avatar and name style, go to the
user, then `profile`'s, its bio, pronouns, banner, colour and theme,
to its profile, each only when it has any, then the server whose tag
it wears, when that changed, to its own endpoint. USER_UPDATE follows.
The kept profiles go even when a request fails, as those before it
changed what Discord has.

## `Discord::forget_own_profile`

Drops this account's kept profiles, so they're fetched afresh: in
`guild`, or everywhere once the main profile changed.

## `Discord::kept_frame`

The layers of the profile frame sold as `sku`, if they were asked
for already: `Some(None)` for a SKU that isn't a frame.

## `Discord::profile_frame`

The layers of the profile frame sold as `sku`, from the shop's
`GET /collectibles-products/{sku}`, asked for once and kept. None for
a SKU that isn't one.

## `Discord::profile_effect`

The profile effect sold as `sku`: its layers, from the shop, asked for
once and kept for the next few cards. None for a SKU that isn't one.

## `Discord::answer_request`

Accepts a message request, or ignores it. The DM list changes when
Discord confirms it.

## `Discord::remove_reaction`

Removes someone's reaction, as a moderator; `emoji` is in the API's
form.

## `Discord::react`

Adds or removes this account's reaction; `emoji` is in the API's form.

## `Discord::typing`

Shows others that this account is typing in `channel`, for about ten seconds.

## `Discord::ring`

Rings the others in a DM or group DM call this account started, as
Discord's client does: in a DM, a friend at once, and anyone else only
if Discord says they may be rung. Returns whether it rang.

## `Discord::logout`

Ends this login's session on Discord; the token stops working.

## `Discord::add_friend_by_username`

Sends a friend request to whoever has this username.

## `Discord::set_custom_status`

Sets or clears the custom status, everywhere this account is signed
in, and shows it from this session. The change is made as this is
called, so changes go in the order they were asked for.

## `Discord::set_status`

Sets the status, `online`, `idle`, `dnd` or `invisible`, everywhere
this account is signed in, and shows it from this session.

## `Discord::set_show_game`

Shares the game this account plays, everywhere it's signed in, or
stops sharing it. Stopping ends game detection and Rich Presence.

## `Discord::set_display`

Changes how things show, everywhere this account is signed in, and
shows it from this session.

## `Discord::change_part`

Changes one of the display's two messages of the settings, `part`,
with `change`: the one place that writes them, so that every change
to a message, the display's, the theme's or Developer Mode, starts
from the message as it now stands and keeps the fields it doesn't
know.

## `Discord::change_settings`

Changes one top-level message of the settings, `status` or the
display's, with `change`, then has the session show `then` of them
(given the base64 settings sent). As Discord's client does, the
change starts from the settings Discord last sent (`sent`), not from
a request for them, and joins those still on their way: each PATCH
carries the whole message as it now stands, since Discord resets what
a write of it leaves out, so however the writes are ordered the last
carries every change.

## `Discord::set_inactive`

Tells the session nobody has used SelixyYap since `since`, in Unix
milliseconds, or `None` once someone does. As in the web client, the
session then goes AFK after the account's AFK timeout, so Discord
sends notifications to the phone, and shows idle after 10 minutes
if `show_idle`. Only this session's presence changes, not the status
setting.

## `Discord::reconnect`

Offline, connects again now rather than after the wait.

## `Discord::gifs_trending`

The GIF picker's home: trending terms with a GIF each.

## `Discord::gifs_trending_gifs`

The GIFs trending now.

## `Discord::gifs_search`

GIFs for `query`.

## `Discord::gifs_suggest`

Up to `limit` terms to try instead of `query`.
