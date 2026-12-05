# `service.rs` (8)

## `Discord::gif_select`

Tells the provider a search for `query` led to the GIF `id`.

## `Discord::kept_sticker_packs`

Discord's default sticker packs as SelixyYap last saw them, to show
until [`Self::sticker_packs`] answers.

## `Discord::sticker_packs`

Discord's default sticker packs, kept on disk too, for the picker's
pictures to be fetched ahead of it opening.

## `Discord::send_sticker`

Posts sticker `id` in `channel`, as Discord's client does when one is
clicked in the picker. The gateway shows the message.

## `Discord::kept_favorite_gifs`

The account's favourite GIFs as SelixyYap last saw them, to show until
[`Self::favorite_gifs`] answers.

## `Discord::favorite_gifs`

The account's favourite GIFs, kept on disk too.

## `Discord::favorite_gifs_and_emojis`

The account's favourite GIFs and its favourite and used emoji, which
the same settings hold: one request for both, at a start.

## `Discord::places_used`

The servers and channels this account used, by id, as Discord's
clients counted them; see [`crate::frecency`].

## `Discord::set_favorite_gifs`

Keeps `favorites` as the account's favourite GIFs, in place of the old.

## `Discord::set_favorite_emojis`

Puts the account's favourite emoji in Discord's settings, as its
client's star in the picker does: each a custom emoji's id or a
Unicode emoji's Discord name, in the order they were starred.

## `Discord::befriend`

Sends someone a friend request from their profile, or accepts theirs.
The lists change when Discord confirms it.

## `Discord::remove_friend_request`

Ignores a friend request to this account, or cancels one it sent.

## `Discord::unfriend`

Ends a friendship. The lists change when Discord confirms it.
`location` is where in Discord's client it happens, such as
"ContextMenu".

## `Discord::block`

Blocks someone, or unblocks them, from `location` in Discord's client.

## `Discord::ignore`

Ignores someone, or stops ignoring them.

## `Discord::set_friend_nickname`

Sets the nickname this account gives a friend; empty clears it.

## `Discord::recent_activity`

What someone did lately, for their full profile's Activity tab.

## `Discord::name_widgets`

Names a board's games and applications. What Discord doesn't say
stays as it is, and the board shows without it.

## `Discord::wishlist`

The items on a wishlist, by the id a profile gave, as Discord's client
fetches them for either its own account or someone else.

## `Discord::note`

This account's note on someone; empty when it has none. Discord is
asked once for each user, as its client does.

## `Discord::set_note`

Sets this account's note on someone; empty removes it.

## `Discord::set_member_nick`

Sets the nickname of `user` in a server, this account's own included;
empty resets it. Names change when Discord confirms it.

## `Discord::member_role`

Gives a member a role, or takes it away.

## `Discord::time_out`

Times a member out until `until_ms`, in Unix milliseconds, or with
none ends their timeout; `reason` goes to the audit log.

## `Discord::server_mute`

Mutes a member in the server's voice channels, or unmutes them.

## `Discord::server_deafen`

Deafens a member in the server's voice channels, or undeafens them.

## `Discord::move_member`

Moves a member to another voice channel of the server, or with none
disconnects them from voice.

## `Discord::kick`

Removes a member from a server.

## `Discord::ban`

Bans a member, deleting what they wrote in the last `delete_seconds`.

## `Discord::close_dm`

Closes a DM; the DM list changes when Discord confirms it.

## `Discord::mute_private`

Mutes a DM or group DM for `seconds`, or for good with none, or
unmutes it; the DM list changes when Discord confirms it.

## `Discord::change_notifications`

Changes this account's notification settings for a server, or with
`channel` for a channel or category in it, or with [`PRIVATE`] for a
DM. Snapshots show it when Discord confirms it.

## `Discord::channel_flags`

Sets the `flags` of a server's channel's override, which pin it to
the top of the channel list or unpin it, see
[`crate::notifications::Override::pin_flags`], and add it to the
list or remove it, see [`crate::notifications::Override::follow_flags`].
Snapshots show it when Discord confirms it.

## `Discord::show_all_channels`

Turns a server's Show All Channels on or off by setting its own
`flags`, following the channels `follow` names with theirs; see
[`crate::notifications::show_all_body`]. Snapshots show it when
Discord confirms it.

## `Discord::create_invite`

Makes an invite to a server's channel; its code. See
[`Api::create_invite`].

## `Discord::send_invite`

Invites `user` to a server as Discord's Invite to Server does: makes
an invite to its `channel` that works once and sends its link in a
message to their DM, which opening finds or starts. The DM's and the
message's gateway events show both.

## `Discord::invite`

What an invite shows before joining by it, by its code; see
[`Api::resolve_invite`]. An invite that isn't to a server, which
SelixyYap doesn't join, is refused.

## `Discord::join_invite`

Joins a server by the invite `preview` shows, as Discord's client
does from `from`, showing each captcha Discord asks for first:
`captcha` hears its page's address. The server's GUILD_CREATE
follows, and a snapshot lists it.

## `Discord::guild_preview`

A server's preview, by its id; see [`Api::guild_preview`].
