# `messages.rs`

Acting on messages: reactions, deleting, forwarding, retrying, attachments and the image viewer, and loading history.

## `Application::marks_unread`

Whether a message's menu offers Mark Unread, as Discord's client
does: on a sent message in a Discord channel or DM, or in a thread
this account is in and that isn't archived, since Discord's client
would join it or open it again first.

## `Application::mark_unread`

Marks a Discord message's channel unread from it on, as Discord's
client does: read up to the newest message loaded before it, or
else up to the millisecond before it, with as many mentions as the
loaded messages after that call on this account, every one in a DM.
The "New" divider goes above it, and the channel stays unread while
it shows.

## `Application::choose_forward`

Chooses a conversation to forward to, up to [`FORWARD_LIMIT`] of
them, or leaves one chosen out.

## `Application::search_forward`

Searches the forward dialog's places for `query`. Those chosen by
then list first once it's empty again.

## `Application::toggle_voice_message`

Plays a voice message, from where it paused, or pauses it while it
plays. The button changes at once; the backend's
[`Event::VoiceMessage`] follows.

## `Application::move_voice_message`

Moves a voice message `fraction` of the way through, from 0 to 1, as
its waveform is clicked or dragged: the one playing or paused goes on
from there as it was, and another waits there paused in its place, as
in Discord. Its waveform and time follow at once; the backend's
[`Event::VoiceMessage`] follows.

## `Application::tune_voice_message`

Plays the voice message playing, if one is, as fast and loud as now
chosen.

## `Application::forward`

Forwards the message to the conversations chosen, then `note` to
each as a message of its own, as Discord's client does: the dialog
closes, and with one conversation chosen, it opens. Discord's slowmode
channels get the forward alone.

## `Application::forward_sample`

Adds the forward to the preview's samples of `target`, with `note`.

## `Application::forwarded`

Notes a forward's result in one conversation. Once each of them has
answered, the dialog opens again for those it failed in, with why.

## `Application::load_image`

Downloads the viewer's image at viewing size, unless it has it or is
getting it. The preview shows until it arrives.

## `Application::jump`

Brings a message of the selected room into view: at once when the
timeline has it, else once the messages around it, which the backend
loads in place of the timeline, come.

## `Application::jump_in_room`

Opens a room, unless it's open, and brings its message into view.

## `Application::focus`

Asks for the messages around an item of the selected room, which show
in place of its timeline. Pages on their way are for what shows now,
which the backend drops.

## `Application::later`

Loads the page after a window's newest message, as the timeline does
when scrolled near its end.

## `Application::jump_to_present`

Shows the newest messages again in place of a window of older ones,
or of the one on its way.

## `Application::history_loaded`

Takes in how loading history for the selected room ended.

## `Application::latest_loaded`

The newest messages came. When none after the last read one shows,
as when they were deleted, are of a kind SelixyYap doesn't show or are
hidden as blocked, there's no divider to wait for: the channel
reads like any other once its newest message is in view, as in
Discord's client. A divider that waited for them is placed now, or
without them, from what's kept.

## `Application::seek`

Brings the message being sought into view once the timeline has it.
One that isn't there once the messages around it came, as when it
was deleted, is noted.

## `Application::place_seen`

Settles where the selected room's new messages start, once its
newest messages came: after the last one read when it opened, as
Discord orders them even unloaded, else after the newest it has, so
that only those coming while it's open are new. A room opened with
nothing unread has no divider, but its replies are new the same way.

## `Application::read_latest`

The newest message came into view or left it. Once it's read past
the "New" divider, the bar back to the divider goes, and an unread
Discord channel is read.

## `Application::place_unread`

Puts the "New" divider above the first message after the one last
read when the room was opened, once the timeline has it. Discord's
messages are ordered by their snowflakes, so the divider goes in even
when the last read message is gone; when the timeline has no message
that old, the messages around the last read one load in its place,
as a window, unless they did already. A Matrix room's divider waits
for the message its read receipt is on. The timeline then shows the
divider at its top, once.
