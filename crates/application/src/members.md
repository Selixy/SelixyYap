# `members.rs`

A Discord server member's menu, as Discord's client offers it: what it
shows depends on this account's permissions in the server and on its
highest role against theirs. Roles shows when its submenu has a role:
one this account may give, or one the member holds, which Discord lists
even to who may not manage roles. Each check reads the server the latest
snapshot shares, and the member's roles and timeout from the service's
names, only when a menu opens or a choice is made.

## `TIMEOUT_TIMES`

How long [`MenuChoice::Timeout`] times someone out, in seconds, as
Discord's client offers it: 60 seconds, 5 or 10 minutes, an hour, a day
or a week. Discord allows up to 28 days.

## `BAN_HISTORY`

How far back [`MenuChoice::Ban`] deletes the member's messages, in
seconds, as Discord's client offers it: none, the last hour, 6, 12 or 24
hours, 3 days or 7 days.

## `RoleChoice`

A role in a member's roles submenu.

## `RoleChoice::held`

The member holds it.

## `RoleChoice::grantable`

This account may give it or take it away; the rest show greyed.

## `change`

The change a member's dialog makes, with its choice and what was written.

## `Application::person_choices`

What someone's menu offers: in a Discord server's channel, their
menu as a member of it; elsewhere [`AppState::person_choices`]. Each
invites them to a server, as Discord's do, and offers the open room's
apps' user commands.

## `Application::voice_person_choices`

Someone's menu in a voice channel, from a right click on them in its
call or under it in the channel list: their menu as a member of its
server, with what the call offers, as Discord's has it. Nothing in a
DM's or a Matrix room's call, where the right click sets only their
volume.

## `Application::member_place`

Where someone's menu is a Discord server member's: the server whose
Members is open in its settings, else the open channel of a known
server; for a Discord user.

## `Application::listed_member`

Someone as the open Members of a server's settings lists them.

## `Application::is_member_place`

Whether someone's menu in `place` is a Discord server member's.

## `Application::voice_person`

Someone in the voice channel `place`, as its list shows them.

## `Application::move_targets`

The voice channels someone in the voice channel `place` may be moved
to, by room id and name, in the channel list's order, as Discord's
Move to offers them: for this account, those it may join, which it
joins; for someone else, with Move Members here, those it may move
them to, which it or they may join.

## `Application::move_to`

What moving someone in the voice channel `place` to the voice
channel `to` does, from their menu's Move to or by dragging them onto
it: this account joins it, and someone else is moved there. Nothing
unless `to` is one of their [`move_targets`](Self::move_targets).

## `Application::member_choices`

A server member's menu, in the order of Discord's: who they are and
how to reach them, in a voice channel they're in its mute, their
nickname and how this account stands with them, their roles and
where to move them, moderation in red, then copying their ID. This
account's own leaves out what it can't do to itself.

## `Application::can_call`

Whether a member's call can start from their menu: their DM's, or a
new DM's. Discord's menu doesn't offer an app a call.

## `Application::may_start_dm_call`

Whether a call with someone can start a DM first: Discord's member
menu offers Call for anyone but oneself, an app or someone blocked,
not only friends.

## `Application::member_roles`

A member's roles in the Discord server a place names, shared with
what learned them: the service's names, else the member list's row.

## `Application::timed_out`

Whether a member of the Discord server a place names is timed out
now, as far as SelixyYap knows.

## `Application::is_admin`

Whether a member is an administrator, or the owner, whom Discord
doesn't let anyone time out.

## `Application::may_moderate`

Whether this account may act on another member as `permission`
allows: it holds it and outranks them, which leaves out itself and
the owner.

## `Application::may_rename`

Whether this account may change a member's nickname: its own with
Change Nickname, another's with Manage Nicknames over them.

## `Application::role_choices`

The server's roles for a member's roles submenu, highest first: each
ticked when they hold it, greyed when this account may not give or
take it. Built when the menu opens.

## `Application::mention_person`

Puts `@Name ` in the open channel's draft, after what's there.

## `Application::call_person`

Opens the DM with someone and starts its call, or starts a DM with
them first, whose call starts once it opens.

## `Application::ask_member`

Opens a member's dialog: their nickname, or for another member, a
timeout, a kick or a ban, each only when this account may. A bot is
never offered a ban, as in Discord's client.

## `Application::change_member`

Gives a member a role or takes it away, ends their timeout, or mutes,
deafens, moves or disconnects them in voice, when this account may;
Discord's GUILD_MEMBER_UPDATE or VOICE_STATE_UPDATE shows it.
