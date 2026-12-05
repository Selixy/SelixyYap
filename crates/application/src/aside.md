# `aside.rs`

A Discord thread shown beside the open channel, in place of its member
list, as Discord opens a thread from a message: its timeline, history and
composer, beside the selected room's. Expanding it shows it in place of
the channel.

## `Aside`

The thread beside the open channel.

## `Aside::room`

Its room id.

## `Aside::ready`

Its timeline came.

## `Aside::history_start`

Its first message is loaded.

## `Aside::seen`

The message its new ones follow, as [`AppState::seen`] is the
selected room's: the last read when it showed, or the newest its
first messages had.

## `AppState::aside_room`

The thread beside the open channel, as it lists.

## `AppState::aside_draft`

What the composer of the thread beside holds.

## `AppState::aside_compose`

The message the thread beside's composer replies to.

## `AppState::aside_staged`

The files waiting in the thread beside's composer.

## `AppState::aside_can_attach`

Whether files can be added to the thread beside's next message.

## `AppState::aside_drop_refusal`

Why files dropped on the thread beside can't go with its next
message, if they can't.

## `AppState::shows_room`

Whether a room's timeline is on screen: it's selected, or the thread
beside the open channel.

## `AppState::room_of`

The room whose timeline shows an item: the thread beside the open
channel, or the selected room.

## `AppState::can_write_in`

Whether this account can write in a room on screen: the selected one
or the thread beside it, once its timeline came.

## `AppState::reacts_in`

What reacting this account may do in a room on screen, once its
timeline came, as [`Self::can_write_in`] asks of writing.

## `AppState::can_send_in`

Whether the composer of a room on screen can send what it holds.

## `Application::open_aside`

Shows a Discord thread beside the open channel, as clicking its link
in a message does: at once when it's listed, else once Discord gives
it. Anything but a thread opens as itself.

## `Application::expand_aside`

Shows the thread beside the open channel in place of the channel.

## `Application::aside_earlier`

Loads the page before the oldest message the thread beside shows.

## `Application::aside_timeline`

The thread beside shows its newest messages, and reads them.

## `Application::mark_aside_read`

Reads the thread beside, as the open channel is read while it shows,
unless Mark Unread marked it unread since it opened.

## `Application::send_aside`

Sends what the thread beside's composer holds.
