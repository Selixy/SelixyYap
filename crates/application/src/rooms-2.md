# `rooms.rs` (2)

## `AppState::notification_choices`

A Discord server channel's or category's notification choices.

## `AppState::person_choices`

What someone's menu offers, by Discord user id or Matrix ID: their
profile when SelixyYap knows them, a DM, Discord friendship and
blocking, never for this account; in their DM, what the DM's menu
offers.

## `AppState::can_message`

Whether SelixyYap can open a DM with someone: one that's listed, or a new
one with a Discord friend, a member of the open Discord server's
channel, or a Matrix user.

## `AppState::discord_server_open`

Whether the open conversation is a Discord server's channel.

## `AppState::dm_with`

The listed one-to-one DM with someone.

## `AppState::room_choices`

What a listed conversation's menu offers. The preview's rooms have no
network to read them on or link to.

## `AppState::relationship_choices`

How a DM's or a server member's menu changes how this Discord
account stands with someone: friendship, ignoring and blocking.

## `AppState::server_choices`

What a listed server's menu offers.

## `AppState::is_folder`

Whether an id names a folder of servers on the rail.

## `AppState::folder_servers`

The servers in a rail folder.

## `AppState::folder_choices`

What a rail folder's menu offers: marking its servers read, as
Discord's does.

## `AppState::unread_in_folder`

The channels of a folder's servers with messages to read.

## `AppState::unread_channels`

The server's channels with messages to read.

## `network_link`

A link to a room or server that its network's apps open: Discord's own,
or matrix.to's, through the server a Matrix id names when it names one.

## `network_id`

A room's or server's id as its network knows it: a Discord channel's or
server's, or a Matrix room's or Space's; a Discord message's too, without
the `d:` its timeline item carries.

## `Application::open`

Goes to wherever a conversation is listed and shows it; with `chat`,
a voice channel's chat rather than its call.

## `Application::toggle_switcher`

Opens the quick switcher with nothing searched for, unless a dialog
has the keyboard, or closes it.

## `Application::switch_to`

Goes where the quick switcher found: to a server's channel shown
last, or to a conversation.

## `Application::go_to_call`

Goes to the call this account is in, as the channel line of Discord's
voice panel does, unless it's what shows already: a voice channel's
chat counts, as it's beside the same call in Discord.

## `Application::show_voice_chat`

Switches the selected voice channel between its chat and its call.

## `Application::open_thread`

Opens a Discord thread that isn't listed, as a message's link to it
or a notification from it does, in place of the open room or
`beside` it: Discord tells a user account only of the threads it's
in, so SelixyYap asks for it, and opens it once it lists.

## `Application::thread_opened`

The thread [`Self::open_thread`] asked for couldn't be had.

## `Application::select_room`

A click on a conversation in the list. Clicking a voice channel joins
it, or asks before leaving another call, and leaves what's on screen
as it is, as Discord's client does: the call shows in the voice dock
until the channel is clicked again, or the dock's channel name. A
voice channel whose chat mentions you opens on its chat as it joins,
as Discord's does, and one that can't be joined shows. Restoring a
selection, for example on navigation, never joins.

## `Application::send_pending_message`

Sends what [`Action::MessageFromProfile`] holds once its DM is open
and ready to send, or drops it once something else shows after it.

## `Application::mark_read`

Marks a conversation read, or every conversation of a server, a
folder of servers or a Discord category. The open conversation's
unread banner goes with it, as Discord's does.

## `Application::pin`

Pins a listed DM to the top of the DM list, or unpins it.

## `Application::move_pinned`

Moves the pinned DM `room` to where the pinned DM `onto` is: before
it when dragged up, after it when dragged down.

## `Application::ask_leave_group`

Asks before leaving a Discord group DM, from its menu, as Discord's
client does.

## `Application::load_pictures_first`

Asks for `urls` that aren't in memory, those already asked for too, so
the download of each moves ahead of what was asked for since.

## `Application::walk_history`

Steps back or forward through the places visited, to the next one
still there.

## `Application::show_place`

Shows a place, going to the server or the direct messages it belongs to.

## `Application::select_showing`

Selects a room; with `chat`, a voice channel shows its chat rather
than its call.

## `Application::deselect`

Closes the conversation on screen, leaving none selected.

## `Application::let_go_unread`

Leaving a channel or thread marked unread lets it be read again.

## `Application::show_lists`

Shows the Matrix and Discord lists together, leaving a server or
conversation that disappeared.
