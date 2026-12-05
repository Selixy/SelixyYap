# `lib.rs` (5)

## `AppState::history_unavailable`

The selected room's earlier history isn't on this device (an
end-to-end encrypted Messenger conversation whose archive isn't
restored), which the history's edge says.

## `AppState::history_failed`

Loading earlier history failed. It loads again only when asked
with [`Action::Earlier`], rather than as the timeline scrolls.

## `AppState::detached`

The timeline is a window of older messages, such as those around one
jumped to, that doesn't reach the newest: live messages don't go in
it, and the room counts them as unread. Newer pages load as it
scrolls to its end, and [`Action::JumpToPresent`] leaves it.

## `AppState::loading_later`

A page of newer messages, after the window, is on its way.

## `AppState::later_failed`

Loading newer messages failed. They load again only when asked with
[`Action::Later`], rather than as the timeline scrolls.

## `AppState::jump`

The message the timeline should bring into view and highlight, and a
count that changes with each jump, even to the same message.

## `AppState::first_unread`

The selected room's first unread message as it was on opening the
room, which the timeline draws the "New" divider above. It stays put
while the room is open, as newer messages are read as they come.

## `AppState::seen`

The selected room's message that its new ones follow, as
[`chat::first_new`] takes it: the last read on opening the room, or
once its timeline came without that one, the newest it had. A reply
to this account's message is highlighted only while it's new.

## `AppState::unread_jump`

Changes each time the timeline should bring [`Self::first_unread`]
to its top: once when it's found, and on [`Action::JumpToUnread`].

## `AppState::reading`

The newest message of the selected room is in view, with the window
in front, as [`Action::Reading`] says; a Discord channel is read only
then, as Discord's client reads it.

## `AppState::caught_up`

The newest message was read since the "New" divider was placed, so
the bar that jumps back to it is gone.

## `AppState::confirm_delete`

The selected room's message the user is asked to confirm deleting.

## `AppState::confirm_end_poll`

The message whose poll the user is asked to confirm closing now.

## `AppState::poll_draft`

The poll being made, while its dialog is open.

## `AppState::forwarding`

A message being forwarded, while its dialog is open.

## `AppState::discord_emojis`

The Discord account's favourite emoji and the emoji it uses, which the
emoji picker shows first.

## `AppState::switcher`

What the quick switcher searches for, while it's open.

## `AppState::pins`

The selected DM's pinned messages, a search of it, and adding friends
to it, each while it's open.

## `AppState::threads`

The open Discord channel's list of its threads.

## `AppState::forum`

The Discord forum on screen.

## `AppState::new_thread`

The "New Thread" form beside the open Discord channel.

## `AppState::new_post`

The form for a post in a Discord forum, kept while other rooms show.

## `AppState::hovered_reaction`

The reaction the pointer stayed over, by item and key, who the
latest reactions hovered were, and the Reactions window.

## `AppState::gifs`

The GIF picker, and the account's favourite GIFs once fetched,
counting each change for the stars on messages' GIFs.

## `AppState::stickers`

The sticker picker, and Discord's default packs once they came.

## `AppState::topic`

The selected Discord channel's topic, once the backend has said it.

## `AppState::viewer`

The image viewer, open over the selected room.

## `AppState::video`

The video playing in the selected room.

## `AppState::voice_message`

The voice message playing, or paused, in the selected room.

## `AppState::voice_tuning`

How fast and loud voice messages play, until SelixyYap closes.

## `AppState::profile`

The profile card that's open, shared as [`Self::panel_profile`] is.

## `AppState::selection_version`

Changes when selecting a room, including selecting the same room to retry opening it.

## `AppState::reset_version`

Changes after logout so adapters can clear their inputs and focus sign-in.

## `AppState::staged`

Files waiting in each room's composer for the next message.

The files waiting in the selected room's composer.

## `AppState::edited_profile`

The profile editor, to change: counted in
[`Self::profile_editor_changes`].

## `AppState::people_changed`

One of the people lists changed (see [`Self::people_changes`]).

## `AppState::do_not_disturb`

The Discord account's status is Do Not Disturb, `dnd`, which silences
its notifications and ringing.

## `AppState::opens_discord_route`

Whether SelixyYap can show the place one of Discord's links names, as
the action it maps to would; the browser opens the rest, such as a
server the account isn't in, or any link while Discord is offline.

## `AppState::draft_in`

The draft of the room with this id, such as the thread beside's.

## `AppState::edit`

The message being edited, in the selected room or the thread beside.

## `AppState::message`

A message the selected room or the thread beside it shows.
