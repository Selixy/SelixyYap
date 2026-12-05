# `lib.rs` (10)

## `Action::CreatePost`

Make the post the form describes.

## `Action::CloseNewPost`

Close the form, asking first if something was written; close it
anyway; or go back to it.

## `Action::NewThread`

Open the "New Thread" form beside the open channel: from a message,
by item, or from none.

## `Action::WriteNewThread`

Write the form's name or first message, or choose a private thread.

## `Action::CreateThread`

Start the thread the form describes.

## `Action::CloseNewThread`

Close the form, asking first if something was written; close it
anyway; or go back to it.

## `Action::Search`

Search the selected DM's messages, or a server channel's server;
an empty query ends the search.

## `Action::MoreResults`

Load the next page of the search's results.

## `Action::OpenAddPeople`

Open the picker that adds friends to the selected DM, look among
them, choose a friend or unchoose them, add those chosen, or close it.

## `Action::MuteDm`

Mute a Discord DM, or unmute it.

## `Action::ChangeNotifications`

Change this account's notification settings for a Discord server, by
its server id, or for a channel or category in it, by its room id.

## `Action::PinChannel`

Pin a Discord server's channel, by its room id, to the top of its
channel list, or unpin it with `pinned` false.

## `Action::MoveChannel`

Move a Discord server's channel or category, by its room id, where
dropping it in the channel list lands it; see
[`Application::landing`].

## `Action::MoveServer`

Move a server or a folder of the rail, by its id, where dropping it
on the rail lands it; see [`Application::server_drop`].

## `Action::AnswerMoveSync`

Answer whether a channel dragged into a category takes its
permissions: with `Some(sync)` it moves, and with none it stays.

## `Action::FollowChannel`

Add a Discord server's channel or category, by its room id, to the
channel list that shows only those this account follows, or remove
it with `follow` false.

## `Action::ShowAllChannels`

Show every channel of a Discord server, by its server id, or with
`show` false only those this account follows.

## `Action::JoinThread`

Join a Discord thread, by its room id, or leave it with `join` false,
from the menu Discord's client names `location`.

## `Action::OpenInvite`

Open the invite dialog of a Discord server, by its server id, or of
a channel, by its room id, which makes a link at once; make another
that lasts `max_age` seconds, 0 for good, and works `max_uses`
times, 0 for any number; or close it.

## `Action::InviteToServer`

Send a Discord user an invite to a server, by its server id, from
their menu's Invite to server submenu.

## `Action::OpenJoinServer`

Open Join a Server; look up the invite in what was typed or pasted
into it; open it for a clicked invite link, by its code; join by
the invite it shows, or open the server for a member; open the
captcha Discord asked for again; open the server's form in the
browser; or close it.

## `Action::OpenOAuthLink`

Open a clicked authorization link, by its query; pick the
server it installs to, by its Discord id; authorize it; or
close its dialog.

## `Action::OpenEventLink`

Open a clicked scheduled-event link, by its server and event
ids; mark this account interested in the event it shows, or no
longer interested; or close its dialog.

## `Action::OpenGiftLink`

Open a clicked gift link, by its code; redeem the gift it
shows, when asked; open it in the browser, for a gift only Discord
can redeem; or close its dialog.

## `Action::NewChannel`

Open the dialog that makes a channel of this kind, from a Discord
server's menu, by its server id, or one like a channel in its
category, from the channel's menu, by its room id.

## `Action::AskChannel`

Open a Discord channel's or category's dialog from its menu, which
copies or deletes it; carry it out with what was written, making one
of `kind` where the dialog chooses; or close it.

## `Action::OpenChannelSettings`

Open a Discord channel's or category's settings, by its room id;
what they were given.

## `Action::AskLeaveServer`

Ask before leaving a Discord server, by its server id, or a group
DM, by its room id; tick or untick leaving the group without telling
its other members; leave the one asked about; or stay.

## `Action::EditProfile`

Open the editor of this account's main Discord profile, or of its
profile in a Discord server, by its server id or one of its
channels' room ids; change a text in it; read a picture chosen for
its avatar or banner; go back to the fallback's; save what changed;
open Discord's Nitro page, which some fields take; or close it.

## `Action::UndoProfileEdits`

Undo every change in the profile editor, as its bar's Reset does.

## `Action::OpenServerSettings`

Open a Discord server's settings, by its server id or one of its
channels' room ids; go to another page; change a text of the page,
read a picture chosen for the server or remove one; undo or save
what changed, as the bar's Reset and Save Changes do; or close
them. Leaving a page with unsaved changes shakes the bar instead.

## `Action::Roles`

Something done on Roles in a server's settings.

## `Action::Emoji`

Something done on Emoji in a server's settings.

## `Action::Stickers`

Something done on Stickers in a server's settings.

## `Action::Members`

Something done on Members in a server's settings.

## `Action::Ownership`

Something done in Delete Server's or Transfer Ownership's dialog.

## `Action::Invites`

Something done on Invites in a server's settings.

## `Action::Bans`

Something done on Bans in a server's settings.
