# `compose.rs`

The composer: drafts, replies and edits, mentions, files and sending.

## `Application::set_draft_in`

Changes the draft of a room on screen: the selected one, or the
thread beside it.

## `Application::begin_edit`

Opens a message of this account's for editing in place, in a field of
its own: the room's draft and any reply stay as they are.

## `Application::cancel_edit`

Closes the edit, and the question about deleting its message if that
was asked.

## `Application::save_edit`

Saves the edit. Text that didn't change closes it without asking
Discord; no text at all asks whether to delete the message, unless
files stay on it, which an empty text may be left with.

## `Application::outgoing_body`

What a message carries on the wire for text as typed in a room: links
without tracking, mentions and custom emoji written as Discord has them.

## `Application::unstage_in`

Takes the file at `index` out of a room's next message.

## `Application::toggle_spoiler_in`

Marks the file at `index` of a room's next message as a spoiler, or
not, where the room has them.

## `Application::send_text_in`

Sends `text` in a room as its composer would, leaving what the
composer holds as it was.

## `Application::send_in`

Sends what the composer of a room on screen holds: the selected
room's, or the thread's beside it.

## `Application::stage`

Adds files to the selected room's next message, saying why any can't go.

## `Application::stage_aside`

Adds files to the thread beside's next message, saying why any can't go.

## `Application::stage_in`

Adds files to a room's next message, up to as many and as large as
it takes, saying why any can't go.

## `Application::finish_compose`

Leave reply mode.

## `has_markdown`

Preview messages render as Markdown when they contain its punctuation.
