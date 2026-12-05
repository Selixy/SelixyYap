# `api.rs` (5)

## `Api::modify_role`

Changes a role with `body`'s fields. Discord answers with the role,
and GUILD_ROLE_UPDATE.

## `Api::move_roles`

Moves roles, `[{"id", "position"}, ...]`. Discord answers with every
role, and GUILD_ROLE_UPDATE for each moved.

## `Api::delete_role`

Deletes a role, and GUILD_ROLE_DELETE follows.

## `Api::role_member_ids`

The ids of up to 100 members holding a role.

## `Api::add_role_members`

Gives a role to these members at once, as Add Members does.

## `Api::set_member_roles`

Sets a member's roles, all of them, as Manage Members' remove does.

## `Api::modify_me`

Changes this account's user: its display name and avatar, as
Discord's profile editor sends them. Discord answers with the user,
and USER_UPDATE.

## `Api::modify_profile_me`

Changes this account's main profile: its bio, pronouns, banner and
banner colour. Discord answers with the profile, and USER_UPDATE.

## `Api::set_server_tag`

Chooses the server whose tag this account wears, or none, as Discord's
profile editor saves it. USER_UPDATE follows.

## `Api::modify_member_voice`

Changes a member's voice state, as the voice menu does: `mute` and
`deaf` for the server's, and `channel_id` to move them, which with
null disconnects them. Discord answers with the member, and
VOICE_STATE_UPDATE.

## `Api::member_role`

Gives a member a role, or with `add` false takes it away.

## `Api::time_out`

Times a member out until `until`, an ISO 8601 time at most 28 days
away, or with none ends their timeout.

## `Api::kick`

Removes a member from a server; they may join again with an invite.

## `Api::ban`

Bans a member, deleting what they wrote in the last `delete_seconds`,
up to a week.

## `Api::create_invite`

Makes an invite to a server's channel that lasts `max_age` seconds,
0 for good, and works `max_uses` times, 0 for any number, as
Discord's invite dialog asks; its code.

## `Api::create_invite_once`

Makes an invite to a server's channel for one person, as Discord's
Invite to Server does: it works once and lasts Discord's default of
a day, and `unique` asks for a new one rather than a similar one
reused; its code.

## `Api::invite`

The code of the invite a request made.

## `Api::resolve_invite`

An invite, as Discord's client asks before joining by it: with the
server's member and online counts, when it expires and what joining
would let this account do. `typed` is what someone typed into Join a
Server, which the client sends along.

## `Api::scheduled_event`

A server's scheduled event, with how many people are interested
in it, as Discord's client asks before showing it.

## `Api::own_scheduled_events`

This account's scheduled-event subscriptions in a server.

## `Api::set_scheduled_event_interest`

Marks this account interested in a server's scheduled event, or
no longer interested in it.

## `Api::gift_code`

A gift code, with the subscription plan it grants, as Discord's
client asks for a gift link in a message: without the SKU's
application, which SelixyYap doesn't show.

## `Api::redeem_gift_code`

Redeems a gift code for this account, in the channel its link was
opened in when it was one, as Discord's client sends it without a
payment source; the entitlement it grants.

## `Api::oauth_preview`

What authorizing an application would do, as Discord's client asks
before showing it; `query` is [`crate::oauth::Request::preview_query`].

## `Api::authorize_oauth`

Authorizes an application, with the query
[`crate::oauth::Request::authorize_query`] makes, in the server
`guild` when it installs to one, with a bot's `permissions`; the
answer says where Discord sends the person next.

## `Api::accept_invite`

Joins a server by an invite, from this gateway `session`, as
Discord's client does; `context` says where, as
[`crate::invite::Preview::context`] makes it. Discord may ask for a
[`Captcha`] first, whose solution goes with the next try.

## `Api::channel`

A channel object, as `GET /channels/{id}` gives it.

## `Api::create_channel`

Makes a channel or category in a server from `body`, a channel
object's fields; the new channel object. Discord sends CHANNEL_CREATE.

## `Api::edit_channel`

Changes a channel's or category's fields that `body` names; Discord
sends CHANNEL_UPDATE.

## `Api::move_channels`

Moves a server's channels and categories, `[{"id", "position",
"parent_id", "lock_permissions"}, ...]`, the last two optional;
Discord sends CHANNEL_UPDATE for each that changed.

## `Api::delete_channel`

Deletes a server's channel or category for good; Discord sends
CHANNEL_DELETE, and moves a category's channels out of it.

## `Api::put_overwrite`

Sets a role's or member's overwrite in a channel or category, as
Channel Permissions saves each one; Discord sends CHANNEL_UPDATE.

## `Api::delete_overwrite`

Takes a role's or member's overwrite off a channel or category;
Discord sends CHANNEL_UPDATE.

## `Api::leave_guild`

Leaves a server, as a member rather than one lurking in it.

## `Api::ringable`

Whether this account may ring the others in a DM, beyond calling them.

## `Api::ring`

Rings everyone in a DM or group DM call who isn't in it yet.

## `Api::stop_ringing`

Stops ringing this account for a call, which declines it.

## `Api::stream_preview`

Shows `thumbnail`, a JPEG as a data URI, as the preview of this
account's live stream, as Discord's client does every few minutes.

## `Api::default_soundboard_sounds`

Discord's own soundboard sounds, which every account may play.
