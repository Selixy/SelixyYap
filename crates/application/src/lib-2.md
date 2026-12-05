# `lib.rs` (2)

## `Forwarding::error`

Why it couldn't be forwarded to those chosen, after a try that
failed there.

## `Forwarding::query`

What the dialog's search looks for.

## `Forwarding::pinned`

Those chosen when the search last changed, which list first while
it's empty; see [`AppState::forward_places`].

## `PlacesUsed`

The conversations this account used, which rank where a message is
forwarded and where the quick switcher goes; see
[`AppState::forward_places`] and [`AppState::switcher_places`].

## `PlacesUsed::uses`

By Discord server or channel id, as Discord's clients counted them,
with this session's uses added.

## `PlacesUsed::pending`

This session's uses, by channel id, added again to each count that
comes.

## `PlacesUsed::visited`

The conversations opened this session, of every network, the latest
first, up to sixteen.

## `PlacesUsed::fresh`

Discord's counts came, or were asked for.

## `PlacesUsed::changes`

Counts changes to the counts and to those opened lately.

## `ForwardSent`

A forward sent, until each conversation it went to answers.

## `ForwardSent::failed`

Where it wasn't forwarded, and why.

## `ForwardSent::notes_unsent`

Where the message added to it wasn't sent, and why.

## `Viewer`

An image attachment shown large, and the message's other images to step to.

## `Viewer::index`

The attachment shown, by its place in the message.

## `Viewer::pictures`

Images at viewing size by attachment: `None` while one downloads,
else the image or why it can't show.

## `ProfileView`

A person's profile card: beside the member list, or large over the window.

## `ProfileView::loading`

The rest of a Discord profile is on its way.

## `ProfileView::kept`

It shows the profile SelixyYap kept from before while Discord's comes.

## `ProfileView::note`

Why Discord didn't give the rest.

## `ProfileView::board_open`

The full profile's Board, Activity or Wishlist tab has been opened,
so a profile that comes later is asked after in turn.

## `ProfileTab`

A tab on the full profile that asks Discord for more when it first opens.

## `DmScreen`

A screen the top of the DM list opens in place of a conversation.

## `DmScreen::Requests`

Friend requests, message requests and spam.

## `DmScreen::Archives`

What was archived, from every source: see `archives.rs`.

## `HistoryPlace`

Somewhere the main area shows, which the title bar's back and forward
arrows return to. Settings are not one: they open over the window, as in
Discord's client.

## `HistoryPlace::Room`

A conversation, by its room id.

## `HistoryPlace::Dm`

A screen of the DM list.

## `HistoryPlace::Browse`

Browse Channels, for the server with this id.

## `RoleView`

A role someone clicked in a message: its name and the members known to have it.

## `RoleView::members`

`None` while they're on their way.

## `Compose`

What the composer's next send does in a room, besides sending a new message.

## `Compose::ping`

Whether the reply notifies the person it replies to.

## `Editing`

A message of this account's being edited in place, as Discord's inline
editor does: its own field, apart from the room's draft and from a reply
the composer has open. One message is edited at a time.

## `Editing::room`

The room the message is in, which may be the thread beside.

## `Editing::text`

The text as it stands in the field.

## `Editing::original`

The text the field started with, to tell an edit that changed nothing.

## `AppState::interactions`

Bots' controls and forms used, waiting for Discord's word.

## `AppState::app_commands`

The open room's apps' commands, once the person typed `/`.

## `AppState::interaction_modal`

A bot's form, open.

## `AppState::slash`

The `/` picker and the app command being written in the composer.

## `AppState::interaction_failed`

The message whose control last failed, and what its components say.

## `AppState::select_menu`

The choices of a bot's select menu, in a message or a form, open.

## `AppState::discord_online`

Discord is linked on this device and connected.

## `AppState::discord_user`

The linked Discord account's user id.

## `AppState::discord_presence`

Its status as its settings keep it: `online`, `idle`, `dnd` or
`invisible`.
