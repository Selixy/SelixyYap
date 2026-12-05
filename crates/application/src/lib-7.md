# `lib.rs` (7)

## `Relation::Outgoing`

This account sent them one.

## `Relation::Bot`

A bot or an app, which Discord refuses friend requests to.

## `Action::CloseSelect`

Closes the open menu: a menu of several options sends what changed,
as Discord's does when its dropdown closes.

## `Action::SetModalField`

The form's field at `index` takes `value`: a text input's text, the
option a radio group picks, the option a checkbox group checks or
unchecks; a checkbox is checked or unchecked whatever it is.

## `Action::AddModalFiles`

Files for the form's file upload at `index`, after those it has.

## `Action::RemoveModalFile`

The form's file upload at `index` leaves out its `file`th file.

## `Action::SlashQuery`

The draft is `/` and what follows it, to find an app command by.
See application/slash.rs.

## `Action::PickCommand`

One of the commands the picker offers, by its place.

## `Action::SetCommandOption`

What the person entered for an option of the command being written.

## `Action::RunAppCommand`

Runs the command `command` (its id in the index), on `target`, the
message item or user a context-menu command acts on, or as written
in the composer with none.

## `Action::AskAppCommands`

A message's or a person's menu opened: asks for the open room's
command index, unless it's kept, for the menu's "Apps".

## `Action::FocusCommandOption`

The composer writes this option of the command, as Tab or a click on
its pill moves to it.

## `Action::CloseCommand`

Escape closes the list over the composer, then the command being
written; with `true`, Backspace in an empty first option puts the
command's name back to pick another.

## `Action::DismissEphemeral`

Hides an ephemeral message, the item, as Discord's "Dismiss message"
does: only here, with no request. Phase 1d; application/ephemeral.rs.

## `Action::MarkRead`

Mark a listed conversation read, or every conversation of a listed
server, as their menus do.

## `Action::Open`

Go to wherever a conversation is listed and open it.

## `Action::PrefetchHistory`

The pointer rested on a channel's, direct message's or thread's row: its
newest messages are fetched for the disk cache, without opening it, marking
it read or changing the navigation. Voice, forum, locked and request rooms,
and the open room, ask for nothing. See [`DiscordCommand::PrefetchHistory`].

## `Action::PrefetchServer`

The pointer rested on a server in the rail: [`Action::PrefetchHistory`] for
the channel that opens with it, the last one visited there, else the first
text channel.

## `Action::OpenChat`

[`Action::Open`], showing the conversation's messages: a voice
channel's chat rather than its call, as a notification from it does.

## `Action::ShowVoiceChat`

Show the selected voice channel's chat, or with `false` its call.

## `Action::GoToCall`

Go to the call this account is in, from the voice panel's link to it:
its server and channel, or its DM; nothing while it already shows.

## `Action::OpenAside`

Show a Discord thread beside the open channel, as its link in a
message does; anything else opens as [`Action::Open`] does.

## `Action::ExpandAside`

Show the thread beside the open channel in place of it.

## `Action::AsideEarlier`

Load the thread beside's earlier messages.

## `Action::CancelAsideCompose`

Leave reply or edit mode in the thread beside.

## `Action::StageAside`

Add files to the thread beside's next message.

## `Action::UnstageAside`

Take the file at this index out of the thread beside's next message.

## `Action::ToggleAsideSpoiler`

Mark the file at this index of the thread beside's next message as a
spoiler, or not.

## `Action::MentionQuery`

The `@` or `#` word being typed in the composer changed, or there's
none now: its sigil and what follows it.

## `Action::OpenNewDm`

Open the dialog for starting a DM, look for people in it, start one, or close it.

## `Action::EditLast`

Edit this account's newest message that can be edited, as Up in an empty
composer does.

## `Action::Edit`

Open this message of this account's for editing in place.

## `Action::SetEditText`

The text of the open edit's field changed.

## `Action::SaveEdit`

Save the open edit; an empty one asks whether to delete the message.

## `Action::CancelEdit`

Close the open edit, dropping what was typed in it.

## `Action::DeleteNow`

Delete a message without asking first, as Shift and a click on its
Delete do in Discord's client.

## `Action::Vote`

Vote for these answers of a Discord message's poll, by item, in
place of this account's vote; none takes it back.

## `Action::OpenPollDraft`

Open the "Create a Poll" dialog for the open Discord conversation.

## `Action::AskEndPoll`

Ask to make sure before closing this account's poll, by item.

## `Action::EndPoll`

Close the poll asked about now.

## `Action::ShowVoters`

Open the Reactions window on who voted in a message's poll, by
item: for one answer, or the first.

## `Action::PinMessage`

Pin a message of the selected room to its pinned messages, or
unpin it if it's there.

## `Action::MarkUnread`

Mark a Discord message's channel unread from that message on, as
Mark Unread in its menu, or Alt+Enter on it, does.

## `Action::StartForward`

Open the forward dialog for a message of the selected room.
