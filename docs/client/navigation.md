# Rail and sidebar

The rail (`rail.rs`) holds, from the top: the DM home (the logo; its
badge counts DM mentions and friend
requests), the DMs with unread messages, a line, then the servers and
folders, then the "Add a server" tile after the last of them, which opens Join a Server (a plus
cut from a disc on a raised ground, a step toward the rail's at rest; it has no menu and is
there while Discord is connected or in the preview). Each tile has its pill at the
rail's edge (open, pointed at, unread), its mentions in a red badge, a
speaker at its top right, and its name in a tooltip;
a server out of reach in a Discord outage shows faded, its tooltip "Name
(unavailable in a Discord outage)".
The speaker is green while this account is in a call there, and grey
while others are in a Discord server's voice channels. It follows
Discord's server list (GuildMediaStateStore): a screen when someone
shares theirs, else a camera when someone has theirs on, else a speaker;
in the call this account is in, a screen only for its own share. Those
counted are in voice channels this account may see, other than Stages,
the inactive (AFK) channel and muted channels (Discord leaves out only
a channel muted itself, not one in a muted category), and aren't
blocked or ignored. A muted server shows none unless this account is in
a call there.
Under the pointer, a server with people in voice has a card for its
tooltip, made then and only for it: its name, then each busy voice
channel's name, by a screen when someone in it shares theirs, else a
speaker, over its people's overlapping faces, the first four channels
and six faces each, with how many more. Discord's card puts everyone in
one row; by channel, it says who is together. A muted server still lists
them.
A folder opens and closes on a click, its servers on a strip of its
colour; closed it shows its first four servers' icons, and the speaker
only for the call this account is in, as Discord's does.
Servers and folders drag on the rail (`rail_arrange.rs`, the drag state of
`arrange.rs` shared with the sidebar's): a tile pressed and moved 4 px
(`widgets::Drags`, so a click still opens it) follows the pointer faintly;
over the upper half of another tile a green line marks the drop before it,
over the lower half of a server or a folder a green dot marks joining it
(two servers make a folder), over the lower half of a folder's last server
the line goes below it, and over the add-a-server tile last of all. A
folder moves whole, never into another or among a folder's servers. The
rail scrolls near its ends. The tile follows the pointer by where it was
taken, across and down, over the whole window, at 70 % opacity on a shadow;
a dashed rounded place (40 px, 12 px corners) stays where it was; an open
folder that is dragged folds, its servers gone from the rail until it's
let go; no tooltip shows while a tile is dragged except the name of the
server or folder it would join, beside that tile; a closed folder it would
join gets a green ground and outline, an open one a green strip, and a
server a lit face. It is the account's own setting, so any
connected account may; the core decides each drop
(`Application::server_drop`, `Action::MoveServer`) and the list shows
at once, as written to the settings (see
[Moving servers and folders](../discord/servers.md#moving-servers-and-folders)).
A large group of another messenger is a server of the rail too and drags
like the others, its place kept on this device and never sent to Discord
(see [Large groups as servers](../bridges.md#large-groups-as-servers)).
A right click on a server, a folder or an unread DM opens its menu, the
one its row in the sidebar opens; a folder's marks its servers read, and
it has none while they are. While a folder is open, a folder's menu also
offers Close All Folders, which closes them all on this device.
In the GPUI window those menus list their entries in Discord's order and groups
(`zones/nav/src/common/menu/look/layout.rs`): what the layout does not name,
such as Archive or Copy Link on a server, is not shown. Muting and the
notification settings open a second menu beside their entry. A right click on a
member, an avatar or an author's name opens the person's menu
(`overlay/menu/person`): Profile, Mention, Message, the friend and ignore
choices, and Copy User ID.

The sidebar's right edge and the member list's left are each a kit
`Splitter` laid over the panel's edge (`app/view/`, `members.rs`): a drag
sets `sidebar_width` or `members_width` in the layout, within the panel's
limits and what leaves the conversation 420 px, and letting go writes it;
a double click unsets it. Everything that places itself by either panel
reads `sidebar::width`, `members::width` or `conversation::navigation`,
never the panels' own widths.

The sidebar (`sidebar/`: its rows' model in `rows.rs`, the top, channels,
voice and DM rows each a file) shows, on the DM
home, the search field (which keeps the DMs whose names hold its text,
and empties as the rail goes elsewhere),
Friends and Requests (rows 38 px tall, in the navigation greys), "Direct
Messages" and each DM with its person's
presence, the voice channel they're in (a click goes to it, in its
server) and what they're up to; a Discord DM's row, under the pointer or
while selected, has a close button (an x), which closes the DM as its menu's
Close DM does, or for a group asks to leave it as Leave Group does; in a
server its name, which opens the server's menu, then its pinned channels,
then each category's heading and channels. A category folds on a click,
or from its menu's Collapse Category box; Collapse All Categories, offered
while one is still open, folds every heading of the list,
keeping the open channel, unread ones and busy voice channels, as
Discord's does; under the pointer its heading offers a "+" that makes a
channel in it, where this account may. A channel's row shows its kind's
icon, its unread mark at the sidebar's edge, its mentions, and muted or
locked faint; a forum's row counts its unread posts in a bold number
where a text channel's mentions go, and its badge the mentions in its posts
(the row alone: the server's badge counts each post already); a channel's
row under the pointer or while selected offers Create invite, to that
channel, for those who may invite; a busy voice channel lists who is in it (the call this
account is in, in the call's order: this account first; this account in
the call from another client dimmed until pointed at, without its marks,
its tooltip "Connected on another client") and how long the
call has gone on, which a timer set for the next whole minute brings up
to date only while one shows (the same timer as open polls', the
Activity panel's cards' and Active Now's); under the pointer, a card beside its row names who is there
(how many, who is live or filming, the first eight and how many more), put
away by a click or its menu until the pointer leaves. A voice channel with a chat offers Open chat on its row under
the pointer or while selected, which shows the chat without joining; the
header's button goes back to the call's view, or to the chat again. A right click on
a row opens its menu (`place_menus.rs`), built from the core's
`menu_choices`, at the pointer, each row with its icon. A server's
menu mutes it (for a time, in a submenu, or until it's turned back on
with a click on the row itself) or unmutes it, saying until when; its
Notification settings' submenu picks the level and ticks Suppress
@everyone and @here and Suppress all role @mentions; Hide muted channels
and Show all channels are boxes ticked in place. A channel's or category's
mutes it the same way and picks its level (or its category's or server's
default, named under it); the header's bell opens the open channel's
mute and levels under it, 6 px down from its left edge. Pin and Unpin, Add to and Remove from the channel list,
Unfollow category, Join and Leave thread, Invite, Create channel and
category, Duplicate and Delete, and Leave server go to the core, those
that ask first or need more opening their dialog (see
[dialogs](dialogs.md)). A menu
taller than the window scrolls, kept inside it. A
DM's menu mutes it for a time and, for its person, offers what their own
menu does, with Invite to server and Apps in submenus. A group DM's menu
is Discord's: Mark As Read, Pin, Mute Conversation (for a time), Leave
Group (asking first) and Copy Channel ID; it offers no call.

In a Discord server, channels and categories drag to move them
(`arrange.rs`): each category and
each channel showing outside a folded one has a place, as Discord's client
lists them (pinned channels and threads stay put). A row pressed and moved
4 px (`widgets::Drags`) starts a drag where the core lets this account
move it; a press let go sooner is a click. While it's dragged, a faint copy
follows the pointer, the rows it can't land among dim (all under a
category, voice and text channels under each other), the green line
(`drop_line_view`) marks where it would land, across the top of the row it's
over when dragged up and the foot when dragged down, and the list scrolls
8 px each 16 ms while the pointer is within 40 px of its ends. Let go over
a place it may land on, the core moves it there; a channel moved into a
category whose permissions it could take asks first, "Sync permissions?",
Sync Permissions or Keep Current Permissions, closing it leaving the
channel where it was.

Someone listed under a voice channel drags the same way onto another
voice channel of the server, which moves them as their menu's Move to
does (`Application::move_to`: this account joins it, someone else is
moved there), where Move to offers one. While they're dragged the channels
it offers stay bright and the rest of the list dims, the one under the
pointer is outlined in the same green, they follow the pointer just below
it, and the list scrolls near its ends; let go anywhere else, beside the
list included, or Escape, and nothing moves. The drag stops once no
channel listed takes them, as when another list shows.

A server's top: with a banner, the picture with a
shade over its top and the name and chevron in white on it, the banner
asked for only while the server is open; Invite people beside the name for
those who may invite; under it, while the server shows its Boost progress
bar, the Boost Goal pill (its boosts of 33, filled in pink); and, on a
server with events or one where this account may create them, the
"N Events" row, whose menu lists
each event with "Happening now" or when it starts and where, or "No
upcoming events" greyed; an event's row does nothing. A verified
server's name has Discord's green badge before it
(`Look::drawn`, an icon in its own colours), a Community server's the
Community badge, and another at Boost level 1 to 3 has the level, its
number in a scallop, before the name.

The account's card (`account.rs`) spans the foot of both: the avatar with
its decoration and presence, in a green ring while the microphone carries
voice in a call (without a Discord presence, in the preview, a dot instead: the accent in the preview, green online, grey
offline), the name and status (the username under the
pointer), with the account's nameplate filling the card (`PlateRow::account`:
.4 strong, .6 and playing under the pointer, its palette from .1 to .4), and
the mic, headphones and Settings. The avatar and the name open the
status's popover once Discord is linked. The mic and headphones mute and
deafen in a call, greyed while it joins or leaves; out of
one they set whether the next call starts unmuted or deafened. The carets
beside the mic and headphones open the input and output menus, and a muted
or deafened one sits on a dark ground with a faint seam before its caret. Settings
open on the section they last showed (`Window::settings_section`), My
Account at first. While
SelixyYap is offline (not in the preview), Reconnect stands before Settings
and connects again at once (`Action::RetrySync`), greyed while a sync
runs. The call's
dock sits above the card while this account is in a call (see
[calls](calls.md)).

In a voice channel someone is in, each person's row shows them speaking
(a green ring), muted or deafened, and LIVE while they stream, which
watches the stream on a click, joining the call first. A click on the
row opens their card at the pointer, and a right click their voice menu.

Open folders, folded categories and Developer Mode (which shows Copy ID)
are kept in the data folder's `layout.json` (`layout.rs`), and so is what
the core counts of this device's use, handed back to it as the window
opens (`Layout::remember`, `Layout::keep_uses`): each server's channel
last open, which a click on the server opens again, how often each
reaction was added, and the stickers sent and kept. The last channels
are handed back again whenever a backend starts (`Client::started`), as
signing out forgets them. Each change
sets its one key in the file as
it's kept in memory, and a thread of its own writes it a second after the
changes stop (reading it, and the window ending, write what waits first),
through a file beside it renamed over it (`selixyyap_core::layout_file`).
A key that doesn't read loses
only itself, and a file that isn't a layout is kept aside as
`layout.json.unread` rather than overwritten.

Browse Channels (`browse_channels.rs`),
from the top of a Community server's list, takes the conversation's place:
a search of the channels' names, then each category's heading with its
Follow category switch and its channels, each with its icon, name, topic,
View, Open or Join, which does what a click on the channel in the list
does (Join joins a voice channel's call), and a box ticked while the
channel list follows it; a
click on the row ticks it or clears it, unless its category follows it.

## Archives

Under the rail's servers come two tiles: Add a Server (a plus, as Discord's
guild bar draws it: its create-or-join dialog, `Action::OpenJoinServer`) and
Archives. The Archives tile opens a screen in place of a conversation
(`DmScreen::Archives`, `contacts/discord/archives.rs`): every archived server, channel
and DM, of every source, by kind and name. A row opens where the item lives
(a server or its conversation, which stays listed while open); its Unarchive
button brings it back. The tile carries a dot for unread and a badge for the
mentions of what is archived.

Right click > Archive / Unarchive is in the menu of a server, a channel and a
DM (`MenuChoice::Archive`, `Action::Archive`). An archived item leaves its
list (`AppState::server_hidden`, `scoped_rooms`) unless it is open, and no
longer counts on the rail's marks. Where it is kept: WhatsApp conversations on
the account (see `bridges.md`); a Discord server in a server folder named
"Archives" that stays last in `guild_folders` (Discord has no archive of
servers; the official client shows that folder at the bottom, here it is not
on the rail and its servers are in the Archives screen; unarchiving takes the
server out of it, and the folder goes when empty; `application/archive_folder.rs`,
the folder found by the id `layout.json` keeps under `archive_folder`, else by
its name); Discord's channels and the rest in `layout.json` under `archived`,
never sent anywhere. An archive made offline, or kept by an earlier version,
moves into the folder at the next connection.

Dragging a server of the rail onto the Archives tile archives it
(`ServerDrop::Archive`, lit like a folder that would be joined).

Leaving: a WhatsApp group (the rail, the DM list, a community's groups) or
community offers Leave group / Leave community, asking first, which sends the
sidecar's `chat.leave` (`BridgeCommand::Leave`, `Network::leaves_groups`) and,
once it answers, the conversation and its server go. The other messengers'
libraries give the sidecar no such request, so their menus don't offer it.

## In the GPUI window

The navigation is `crates/gpui/zones/nav` (`selixyyap-gpui-nav`): `Rail`, `Sidebar`
and `AccountPanel`, three views of the session. Each is a virtualized list or a
card drawn from rows made from the core's state (`model/`), and the right-click
menu is made from the core's `AppState::menu_choices`. The rail, like the conversation,
the member list and the composer, takes the client theme's gradient by level
([themes](../themes.md#discord-client-themes)).

- The rail: the DM home, the DMs with unread messages, the servers, the folders and the
  messengers' groups; a closed folder shows the first four of its servers in a
  2 by 2 grid, each with its outer corner rounder.
- The account panel, at the foot of the rail and the sidebar: the account's avatar
  with its status, its name, its status and its activity line, the microphone and
  headset with their devices, a Settings cog (which opens Settings,
  [Settings](settings.md#in-the-gpui-window)) and Reconnect while offline; above it
  the Voice Connected panel while in a call. A nameplate the account wears is drawn
  on it ([nameplates](people.md#nameplates)).
- A server's sidebar lists the channels in the order of `selixyyap-nav` with
  collapsible categories, threads tied to their channel by a line, and the people
  in a voice channel (who speaks, their microphone, headset, camera and the stream
  to watch; a click opens the profile, a right click their volume).
- The DM sidebar starts with three top entries, then the Direct Messages heading
  with a button to start a new message, then every conversation in the order of
  `list_directs`, without the archive filter (`rooms_in_scope(false)`), or an empty
  note. The window shows no Archive entry and no app-local pin: a DM's pin is
  Discord's, and reading it is not done yet, so the list has no pins for now.
  - Friends opens the Friends page in the window and is chosen while that page is
    shown; a badge counts the incoming friend requests that are not spam.
  - Nitro opens discord.com/nitro and Shop discord.com/shop, each in the browser.

### The Friends page

The Friends page (`crates/gpui/screens/dialogs/src/pages/friends/`) has the Friends
title, four tabs and a Friend Request button (which opens the add-friend dialog),
and a search that filters the list shown. The chosen tab is a primary button.

- Online: the friends who are not offline, under a count title.
- Friends: all of them. Both lists are sorted by name, each row is an avatar with its
  status, the nickname if there is one, then the activity or the presence, with a
  Message button; an empty list says so.
- Pending: the requests received and sent, each with accept and decline (cancel for a
  sent one), disabled with a note when the request's messenger can't do it.
- Blocked: the people blocked, with their unblocking.

