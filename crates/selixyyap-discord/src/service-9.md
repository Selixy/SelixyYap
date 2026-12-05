# `service.rs` (9)

## `Discord::scheduled_event`

What a server's scheduled event shows from its link, and
whether this account is interested in it; see
[`Api::scheduled_event`].

## `Discord::set_event_interest`

Marks this account interested in a server's scheduled event, or
no longer interested in it.

## `Discord::gift`

What a gift shows before it is redeemed, by its code; see
[`Api::gift_code`]. An answer without a gift code is refused.

## `Discord::redeem_gift`

Redeems the gift with this code for this account; `channel` is
where its link was opened, when it was a channel. Discord sends
the entitlement it grants over the gateway.

## `Discord::oauth_preview`

What authorizing the application `request` names would do; see
[`Api::oauth_preview`].

## `Discord::authorize_oauth`

Authorizes the application `request` names, in the server
`guild` when it installs to one; the address Discord sends the
person to next.

## `Discord::channel_settings`

A channel's name, topic, slowmode in seconds and whether it's
age-restricted, as its dialog edits them.

## `Discord::create_channel`

Makes a channel of `kind`, `0` for text, `2` for voice or `4` for a
category, in a server, in the category `parent`, or copying the
permissions, topic, slowmode, age restriction and voice settings of
`copy_of`, as Discord's Duplicate Channel does; its id. Snapshots
show it once its CHANNEL_CREATE comes.

## `Discord::edit_channel`

Renames a channel or category, and for a text channel sets its
topic, slowmode and age restriction too.

## `Discord::move_channels`

Moves a server's channels and categories, as dragging them in the
channel list does, locking the permissions of the channel `lock`
names to its new category's. The list shows them moved at once,
and as they were again if Discord refuses.

## `Discord::set_server_list`

Puts the servers in the order and folders `entries` give, as
dragging them on the rail does, in the account's settings, so every
client has it: each entry is a folder, or with an empty `id` one
server outside any. The rail shows it at once, and as it was again if
Discord refuses.

## `Discord::delete_channel`

Deletes a server's channel or category for good.

## `Discord::put_overwrites`

Sets these overwrites on a channel or category, one request each,
one after another, as Channel Permissions saves them; the first
Discord refuses stops the rest.

## `Discord::delete_overwrite`

Takes a role's or member's overwrite off a channel or category.

## `Discord::sync_overwrites`

Gives a channel exactly these overwrites, its category's, as Sync
Now does.

## `Discord::open_thread`

Learns of a thread of a server, by id, to open in place of the
channel on screen, or `beside` it: snapshots list it while it's on
screen, as Discord tells a user account only of the threads it
joined. One the server's snapshot or an open list of threads has
opens from that; SelixyYap asks Discord for the rest.
`listed` is what [`Self::listed_thread`] gave for it.

## `Discord::threads`

A page of a server channel's threads, as its list of threads shows
them: the archived ones, [`api::THREAD_PAGE`] from the `offset`th,
those with the newest messages first; or with a `name`, the active
and archived ones Discord finds by it. Their owners' names are
learnt, waiting a while for them. Discord indexes a channel the
first time it's searched, and asks to be asked again until it has.

## `Discord::posts`

The first messages of a forum's posts, by id, at most
[`api::POSTS_PER_ASK`] of them, as their cards show them; the names
of those who wrote them come first, if they come soon.

## `Discord::starters`

Posts' first messages as their cards show them, learning their
authors' names.

## `Discord::activity_feed`

The Activity panel's feed, asked from where the last answer left off.

## `Discord::activity_feed_stale_wait`

How long to wait before asking again once Discord says the feed went
stale: as it says then, else as the feed said.

## `Discord::activity_people`

Who of `users` a channel's Activity panel may show, with the name and
picture it shows them by: those in its server who can see it, as
Discord's client filters its feed. None for a server that doesn't
show the panel.

## `Discord::learn_members`

Learns the names of these members of a server, asking the gateway
for those SelixyYap doesn't know yet.

## `Discord::ask_members`

Asks Discord for the server profiles of those of `people` SelixyYap
doesn't know there, waiting a while for them.

## `Discord::listed_page`

The threads of a page Discord gave, this account's thread members
in them and its access set, without those it may not see; kept to
open from while the list is open.

## `Discord::start_thread`

Starts a thread in a server's text or announcement channel, from
one of its messages or from none, as Discord's client does: a
private one, an announcement thread in an announcement channel, else
a public one, archiving after the channel's default quiet, or three
days. `location` is where in the client it started, such as
"Message". Returns the thread's id; it lists once Discord's
THREAD_CREATE and THREAD_MEMBERS_UPDATE come.

## `Discord::listed_thread`

A thread an open list of threads found, by id, as Discord gave it,
to open with [`Self::open_thread`]; ask before the list closes.

## `Discord::forget_listed_threads`

Forgets the threads a list of threads found, as it closes.

## `Discord::beside`

Shows a thread of a server beside the channel on screen, or with
none, stops; snapshots list it meanwhile.

## `Discord::join_thread`

Joins a thread, or leaves it with `join` false; `location` is the
menu it was chosen from, as Discord's client names it, such as
"Context Menu". Snapshots show it once Discord's
THREAD_MEMBERS_UPDATE comes; one left stays open, as in Discord's
client.

## `Discord::leave_server`

Leaves a server this account doesn't own. Snapshots drop it once its
GUILD_DELETE comes.

## `Discord::leave_group`

Leaves a group DM, `silent`ly or not; see [`Api::leave_group`].
Snapshots drop it once its CHANNEL_DELETE comes.

## `Discord::decline`

Declines a call ringing this account; the call goes on without it.

## `Discord::stream_preview`

Uploads the preview Discord shows of this account's live stream: a
JPEG as a data URI.
