# `member_lists.rs`

The member lists SelixyYap shows beside a channel: the one on screen, those
kept for channels shown lately, and the subscriptions that bring them.

## `LISTS`

Member lists kept for channels shown again.

## `LIST_FRESH`

How long a member list Discord sent stands without asking again. A list
Discord still sends stays current however old.

## `MemberLists::viewing`

Servers with a channel on screen, subscribed again after reconnecting.

## `MemberLists::asked`

The servers asked this session when their busy voice channels'
calls started, with op 43, and the server on screen, a forum's
included, which a new session asks again; none for a DM.

## `MemberLists::listing`

The server and channel whose member list is on screen.

## `MemberLists::group`

The group DM on screen, whose members SelixyYap lists itself.

## `MemberLists::kept`

Member lists of channels shown lately, newest last, to show again at
once while Discord sends them afresh.

## `MemberLists::shown`

The member list of the channel on screen, while connected.

## `MemberLists::subscribed`

The readers each server's subscription lists, while connected.

## `MemberLists::stale`

When the list on screen goes stale, unless Discord still sends it.

## `MemberLists::own`

This account's presence as it last told Discord, which its row
shows: Discord lists it online even while it's invisible.

## `MemberLists::own_presence`

Shows this account's row with the presence it just told Discord.

## `MemberLists::listed`

The channel whose member list is on screen, and how many people can
read it, as [`Snapshot::listed`].

## `MemberLists::connect`

Picks up the list on screen in a new session, which has no
subscriptions: those of servers on screen go again. The server whose
channel is on screen is asked again when its voice channels' calls
started; the others are as they're opened.

## `MemberLists::disconnected`

Drops what only a session had. The list on screen is kept with the
others, so the next session, or the saved account while offline,
shows it again at once.

## `MemberLists::ask`

Asks when `guild`'s busy voice channels' calls started, once a
session: Discord says when one starts or ends after that.

## `MemberLists::server_back`

Asks again when the calls of a server asked this session, or on
screen, started, as it comes back from an outage or is joined again,
having lost its times when it went.

## `MemberLists::view_offline`

Notes a channel on screen while Discord can't be told, and shows the
member list kept for it. With [`PRIVATE`] as the server, notes the
group DM on screen.

## `MemberLists::view`

Tells Discord a server's channel is on screen, and shows its member
list, at once when one is kept for it. With [`PRIVATE`] as the
server, shows the group DM's members. Returns whether the list on
screen changed, and with it the count [`Self::listed`] gives.

## `MemberLists::unsent`

Whether the list on screen is one Discord doesn't send, so it goes
stale.

## `MemberLists::went_stale`

Waits until the list on screen went stale without Discord sending it.

## `MemberLists::refresh`

Asks Discord for the member list on screen, unless Discord already
sends it or sent it within [`LIST_FRESH`]; then it's asked for when
it's due.

## `MemberLists::update`

Takes in a member list update, for the list on screen or one kept;
returns whether the count on screen changed.

## `MemberLists::presence`

Takes in a presence for the list on screen.

## `MemberLists::member_changed`

Shows the list on screen again after a change to someone it lists
that came without a list operation, as GUILD_MEMBER_UPDATE's roles,
nickname or timeout may.

## `MemberLists::user_changed`

Shows the list on screen again after USER_UPDATE changed this
account's display name or avatar, if it lists it.

## `MemberLists::group_event`

Shows the group DM's members again after an event that may change
them. Server events, such as presences in a server, don't.

## `MemberLists::publish_group`

The members of the group DM on screen.

## `MemberLists::show_own`

Gives this account's row its own presence, as Discord's apps do.

## `MemberLists::show_kept`

Shows the member list kept for a channel while Discord can't send it,
as when starting from the saved account.

## `MemberLists::keep`

Keeps a member list Discord sent, for when a channel with the same
readers is shown again.

## `MemberLists::take`

The member list kept for channels with these readers, shown for
`channel`, or an empty one.

## `tests::sync`

Discord's sync of list `id` in server 10, listing Bob.
