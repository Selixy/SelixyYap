# `lib.rs` (13)

## `Application::emoji_cache_current`

The current emoji list was checked: searches and reflows need not
rebuild every server's emoji just to discover there is nothing new.

## `Application::server_icons_prefetched`

The server icons fetched ahead, so each is fetched once.

## `Application::searched`

Names searched for in the selected room, lowercased.

## `Application::pending_open`

A conversation to open once it's listed, such as a DM just started.

## `Application::pending_aside`

A thread to show beside the selected channel once it's listed.

## `Application::first_message`

A thread just started, whose first message, its draft, goes once
it shows beside its channel.

## `Application::aside_visible`

The items in or near the thread beside's view, as last reported.

## `Application::pictured_aside`

The thread beside's timeline as its pictures were last asked for.

## `Application::pictured_rooms`

[`AppState::list_changes`], the navigation and the selected room
when the pictures of the rooms in scope were last asked for: those
rooms are the same until one of them changes.

## `Application::starting_dm`

A DM with a friend is starting, to open once it has.

## `Application::pending_call`

Its call starts once it opens, as [`Action::CallPerson`] asks.

## `Application::pending_message`

What [`Action::MessageFromProfile`] sends once its DM opens.

## `Application::sent_draft`

The composer text of the message being sent, which `Event::SendResult` clears
once sent; the backend has it with its mentions in the network's form.

## `Application::sent_files`

The files sent with it, which leave the composer once sent.

## `Application::seeking`

The message [`Action::Jump`] or [`Action::JumpToUnread`] brings into
view once the timeline has it.

## `Application::focusing`

The messages around one were asked for. Until they come, the
selected room's timelines are of what showed before, and are left.

## `Application::read_marker`

The last message read in the selected room when it was opened, while
the first message after it is still to be found, and whether the
messages around it were asked for.

## `Application::divider_waits`

What shows is what was kept, with the newest page on its way, so the
"New" divider isn't placed yet: see [`chat::Direction::Kept`].

## `Application::held_unread`

The Discord channel or thread on screen that Mark Unread marked
unread: it isn't read again until it's left, as in Discord's client.

## `Application::placing_seen`

[`AppState::seen`] is still to be checked against the selected room's
timeline, once it comes.

## `Application::shown`

Discord channels shown lately, newest last: their timeline and
member list as they were left, shown again at once on going back
while the backend sends them afresh.

## `PendingMessage`

A message to someone, held until their DM is open and ready to send.

## `PendingMessage::shown`

Their DM showed; the message is dropped if something else shows
before it sends.

## `Seeking::unread`

Bring it in view as the first unread message, without highlighting it.

## `SHOWN`

Discord channels whose last view is kept, as many as the Discord side
keeps loaded.

## `LISTED_PICTURES`

DM pictures downloaded for the list. An account can have hundreds of
DMs, and the ones further down keep their initials.

## `KEPT_PICTURES`

Server icons and avatars kept beyond those on screen. One is 64 KB
decoded, and the window keeps a copy of each it shows. The rail, the DMs
listed, a member list and a timeline show a few hundred at most.

## `PICTURED_AROUND`

Timeline rows either side of those on screen whose avatars stay when
pictures go.

## `visible_range`

Where the messages on screen are in `timeline`: from the first to the
last of `visible`, the items the timeline said show; none before it said,
or once they've gone.

## `pictures_on_screen`

The server icons and avatars on screen: the rail, the first DMs listed,
the people in the listed voice channels, the call, `timeline` and the
member list, profiles and people to start a DM with, with the server tags
and role icons by their names. Without `list_avatars`, it leaves out
those the UI's virtualized rows ask for; without `rooms`, the people in
the rooms in scope, which take going through every room.

## `tag_badge`

The address of the picture of a server tag's badge.

## `is_custom_emoji`

Discord's CDN keeps custom emoji under /emojis/.

## `shelved`

A closed channel's recent message metadata, ready to show on reopening.
Preview ownership stays in the backend's shared byte-bounded cache.
Rows without previews stay shared with the timeline.

## `Application::picture_requested`

Whether the picture at `url` was asked for and hasn't been let go
of: a UI asks only for what this says no to, and what came and went
since is asked for again as it shows.

## `Application::let_go_of_effect_pictures`

Lets a profile effect's, frame's or moving banner's pictures go with
its card, rather than with the next trim: each is about the size of
the card, as much as a few hundred avatars.

## `Application::request_pictures`

Asks for the server icons and avatars on screen that weren't asked
for before; see [`pictures_on_screen`]. The timeline, which can hold
thousands of messages, and the rooms in scope, which can be thousands
of channels, are gone through only when they changed: this runs on
every event.

## `Application::unload_emoji_pictures`

Lets go of the custom emoji pictures in memory, but those the messages
on screen and a short scroll away show, the thread beside and the
topic: the picker that asked for the rest closed, the disk cache keeps
them all, and its next look reads them from there. So an account's
emoji cost memory only while they are looked at. The pictures asked for
are forgotten with them, so a look asks again rather than showing
nothing. One is 16 KB decoded.
