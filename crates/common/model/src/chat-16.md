# `chat.rs` (16)

## `DiscordCommand::Pins`

A Discord DM's or server channel's pinned messages; [`Event::Pins`]
follows.

## `DiscordCommand::Threads`

A page of a Discord server channel's threads, by its room id, as its
list of threads shows them: the archived ones from the `offset`th,
or with a `query`, those of any kind whose name it finds.
[`Event::Threads`] follows.

## `DiscordCommand::CloseThreads`

The list of threads closed: forget what it found.

## `DiscordCommand::ViewForum`

A Discord forum, by its room id, shows: hear of its posts as they
come.

## `DiscordCommand::Posts`

The first messages of a Discord forum's posts, by room id, as their
cards show them, at most ten; [`Event::Posts`] follows.

## `DiscordCommand::StartThread`

Start a thread in a Discord server channel, by its room id: from its
`message`, by item, or from none, a `private` one or not, from
`location` in Discord's client, such as "Message".
[`Event::ThreadStarted`] follows.

## `DiscordCommand::PostInForum`

Post in a Discord forum, by its room id: a post named `title` with
the forum's tags by id, and a first message of `body` and `files`.
[`Event::ForumPosted`] follows.

## `DiscordCommand::Search`

Look for messages a search box's `query`, filters and all, finds: in
a Discord DM, by its room id, or a server, by its server id; a page
from the `offset`th found. [`Event::Found`] follows.

## `DiscordCommand::AddToGroup`

Make a Discord group DM with these users, or with `room`, add them to
that group; [`Event::GroupChanged`] follows.

## `DiscordCommand::Mute`

Mute a Discord DM or group DM, or unmute it.

## `DiscordCommand::Notifications`

Change this account's notification settings for a Discord server,
by its server id, or a channel or category in it, by its room id.
Snapshots show the change once Discord confirms it; a failure comes
back as [`Event::Error`].

## `DiscordCommand::MarkUnread`

Mark a Discord channel, by its room id, unread after the message
`last`, a snowflake, with `mentions` of the messages after it calling
on this account, in SelixyYap and with `sync` on Discord, as Mark
Unread in a message's menu does.

## `DiscordCommand::JoinThread`

Join a Discord thread, by its room id, or leave it with `join`
false, from the menu Discord's client names `location`; snapshots
show it once Discord confirms it, and a failure comes back as
[`Event::Error`].

## `DiscordCommand::SetServerList`

Put the servers in this order and these folders, as dragging them on
the rail does, in the account's settings. Snapshots show it at once,
and as it was again if Discord refuses, which comes back as
[`Event::Error`].

## `DiscordCommand::MoveChannels`

Move a Discord server's channels and categories, by the server's id,
as dragging them in its channel list does, locking the permissions
of the channel `lock` names, by room id, to its new category's.
Snapshots show them moved at once, and as they were again if Discord
refuses, which comes back as [`Event::Error`].

## `DiscordCommand::PinChannel`

Set the flags of this account's override for a Discord server's
channel, by its room id, which pins it to the top of the channel
list or unpins it; snapshots show it once Discord confirms it, and a
failure comes back as [`Event::Error`].

## `DiscordCommand::FollowChannel`

Set the flags of this account's override for a Discord server's
channel or category, by its room id, which add it to the channel
list or remove it; snapshots show it once Discord confirms it, and a
failure comes back as [`Event::Error`].

## `DiscordCommand::ShowAllChannels`

Set a Discord server's own flags in this account's settings for it,
by its server id, which turn Show All Channels on or off, with the
flags of the channels it `follow`s by id; snapshots show it once
Discord confirms it, and a failure comes back as [`Event::Error`].

## `DiscordCommand::CreateInvite`

Make an invite to a Discord server's channel, by its room id, that
lasts `max_age` seconds, 0 for good, and works `max_uses` times, 0
for any number; [`Event::InviteMade`] follows.

## `DiscordCommand::SendInvite`

Invite a Discord user to a server: make an invite to its channel,
by its room id, that works once and lasts a day, and send its link
in a message to their DM, opening the DM if need be;
[`Event::InviteSent`] follows.

## `DiscordCommand::ResolveInvite`

Look up an invite to a Discord server by its code, before joining
by it; `typed` is what someone typed into Join a Server, if they
did. [`Event::InviteResolved`] follows.

## `DiscordCommand::JoinServer`

Join a Discord server by the invite `preview` shows, from Join a
Server, or from a clicked invite link with `from_link`.
[`Event::JoinCaptcha`] follows for each captcha Discord asks for
first, and then [`Event::ServerJoined`].

## `DiscordCommand::ResolveEvent`

Look up a Discord server's scheduled event by its server and
event ids, with whether this account is interested in it.
[`Event::EventResolved`] follows.

## `DiscordCommand::SetEventInterest`

Mark this account interested in the scheduled event `preview`
shows, or no longer interested in it.
[`Event::EventInterestSet`] follows.

## `DiscordCommand::ResolveGift`

Look up a Discord gift by its code, before offering to redeem
it. [`Event::GiftResolved`] follows.

## `DiscordCommand::RedeemGift`

Redeem the Discord gift with this code for this account, in the
room `room` names when its link was opened in one.
[`Event::GiftRedeemed`] follows.

## `DiscordCommand::ResolveOAuth`

Look up what authorizing a Discord application from the link
whose query this is would do. [`Event::OAuthResolved`] follows.

## `DiscordCommand::AuthorizeOAuth`

Authorize the application the link whose query this is names,
in the server by its Discord id when it installs to one.
[`Event::OAuthAuthorized`] follows.

## `DiscordCommand::CreateChannel`

Make a channel or category in a Discord server, by its server id,
inside the category `parent` names by its room id, or a copy of
`copy_of`'s channel, by its room id, with these settings;
[`Event::ChannelSaved`] follows with the new one's room id.

## `DiscordCommand::ChannelSettings`

A Discord channel's or category's settings, by its room id, for its
dialog; [`Event::ChannelLoaded`] follows.

## `DiscordCommand::EditChannel`

Change a Discord channel's or category's settings, or delete it;
[`Event::ChannelSaved`] follows.

## `DiscordCommand::ChangeOverwrites`

Change a Discord channel's or category's overwrites, by its room id;
[`Event::OverwritesChanged`] follows.
