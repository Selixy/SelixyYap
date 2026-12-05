# `reactions.rs`

Who reacted to a message, as Discord's client shows them: hovering a
reaction names the first few in its tooltip, and a message's "View
Reactions" opens a window listing everyone, one reaction at a time, a
page at a time. The window keeps no one once it closes. The same window
lists who voted in a Discord poll, one answer at a time.

## `TIP_PEOPLE`

How many people a reaction's tooltip asks for, and names.

## `REACTOR_PAGE`

How many people the Reactions window loads at a time.

## `KEPT_TIPS`

How many reactions' tooltips are kept, so hovering one again doesn't
ask again until its count changes.

## `ReactionTip`

Who a reaction's tooltip names.

## `ReactionTip::count`

How many had reacted when they were asked for: a new count asks
again.

## `ReactionTip::names`

Their names, or `None` while they're on their way or didn't come.

## `ReactionsWindow`

A message's Reactions window.

## `ReactionsWindow::poll`

It lists who voted in the message's poll rather than who reacted.

## `ReactionsWindow::key`

The reaction whose people show, or the poll answer's id.

## `ReactionsWindow::ended`

A page came short: there's no one after it, whatever the count says.

## `ReactionsWindow::can_remove`

This account may remove others' reactions here: a Discord
moderator's.

## `ReactionsWindow::page`

Asks for the page of the window's people after the person `after`.

## `AppState::reaction_tip`

The tooltip of the reaction the pointer is over, once its names came.

## `AppState::window_reactions`

The Reactions window's message's reactions, as its column lists
them: the most first, ties as the message has them.

## `AppState::window_answers`

The answers of the poll whose voters the window lists, in its order.

## `AppState::more_reactors`

Discord has more of the window's people than it loaded.

## `Application::hover_reaction`

The pointer stayed over a reaction, or left the one it was over.

## `Application::show_reactions`

Open a message's Reactions window, by item, on `key`, or on the
reaction most reacted with.

## `Application::show_voters`

Open the window on who voted in a message's poll, by item: for
`answer`, or the first.

## `Application::show_reactors`

Show who reacted with another of the window's reactions.

## `Application::more_reactors`

Load the window's next page of people.

## `Application::remove_reactor`

Remove someone's reaction from the window: this account's, or as a
moderator anyone's.

## `Application::reactors_came`

A page of people came, for a tooltip or the window, or didn't.
