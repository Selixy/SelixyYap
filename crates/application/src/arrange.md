# `arrange.rs`

Dragging a Discord server's channels and categories to move them in its
channel list, as Discord's client has it: who may drag what, where a
drop on a row lands, and the positions Discord is asked for.

## `Landing`

Where a dragged channel or category lands.

## `Landing::Before`

Before or after another of its kind, by room id: a text or a voice
channel, or a category.

## `Landing::First`

First or last of its kind in a category, by room id, or with none
among the channels outside any.

## `MoveSync`

Asks whether a channel dragged into a category takes the category's
permissions, as Discord's client asks when the channel's matched its
old category's, or it had none.

## `MoveSync::channel`

The channel's and the category's names.

## `MoveSync::server`

The move, sent once answered: the server's id, the channel's room
id, and where everything goes.

## `Kind`

Which of a server's lists a channel or category sorts in. Text,
announcement and forum channels share one, voice and stage channels
another, which always lists below the first in a category.

## `Row`

A row of the channel list as dragging sees it: a channel's or
category's id, and a channel's category.

## `Application::draggable`

Whether this account may drag a Discord channel or category, by its
room id, as Discord's client lets it: a category with Manage
Channels in the server, a channel with it in its category, or in
the server for one outside any. Not a thread, nor a channel pinned
to the top, nor anything while the list shows only the channels
followed. A DM pinned on the DM home may, among those pinned.

## `Application::droppable`

Which of the channel list's rows, `shown` by room id from the top,
the row `dragged` may drop on.

## `Application::landing`

Where the row `dragged` of the channel list, `shown` by room id from
the top, lands dropped on the row `onto`, as Discord's client works
it out: a channel takes the place of one of its kind, above it when
dragged up and below it when dragged down; on a category it goes
last in the category above when dragged up, first in that one when
dragged down. A category goes above another when dragged up, and
below the last row of another when dragged down. None where it
can't go.

## `Application::pinned_dm`

Whether `room` is a DM pinned to the top of the DM home, which
drags among the others pinned.

## `Application::drags`

[`Self::draggable`], by the channel's or category's id in `server`.

## `Application::lands`

[`Self::landing`] in `server`, whose channels and categories
`kinds` has.

## `Application::may_land`

Whether this account may drag the channel or category `id` and drop
it where `landing` says: with Manage Channels in the category it
goes in, or in the server outside any, and able to see a category it
moves into.

## `Application::move_channel`

Moves a Discord channel or category, by its room id, where `landing`
says, as dropping it there in the channel list does. A channel moving
into a category whose permissions it could take asks first, as
Discord's client does; see [`MoveSync`].

## `Application::answer_move_sync`

Answers [`MoveSync`]: the channel moves, taking its new category's
permissions with `sync`; or with none, it stays where it was.

## `Application::asks_sync`

Whether moving a channel into `category` asks to take its
permissions, as Discord's client asks: when this account may manage
the permissions of both, the channel's differ from the category's,
and they matched its old category's, or it had none.

## `Application::placements`

The server's id and where its channels and categories go once
`room` lands where `landing` says, as Discord's client asks for it:
each list numbered again from 0 across the server, in the order it
shows, giving those whose position changes, and the dragged
channel's new category. Those in categories this account may not
manage are left out, as Discord's client leaves them.

## `Kinds`

Each of a server's channels and categories by id, with which list it
sorts in and a channel's category.

## `raw`

A channel's or category's id, by its room id.

## `order`

Where a channel's category comes as the list orders by it: those
outside any first, then each category by position.

## `list`

A server's text or voice channels this account may see, in the order
the list shows them: each one's id, category and position.

## `manager`

Where Discord's client asks whether this account may manage a channel
in `parent`: the category, or the server for one outside any.

## `land`

Where the row `dragged` lands on the row `onto`, by channel and
category ids rather than room ids; see [`Application::landing`].
