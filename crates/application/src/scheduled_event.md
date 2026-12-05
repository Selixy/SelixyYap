# `scheduled_event.rs`

A Discord server's scheduled event that a clicked event link opens.
The event is looked up and shown first; marking this account
interested, or no longer interested, waits for the click, as joining
a server by an invite does.

## `EventDialog`

The scheduled event dialog, while it's open.

## `EventDialog::event`

The event looked up or shown, by its id.

## `EventDialog::preview`

What the event shows, once Discord answered.

## `EventDialog::marking`

Changing whether this account is interested.

## `Application::open_event_link`

Opens the dialog for a clicked scheduled-event link, by its
server and event, and looks the event up.

## `Application::toggle_event_interest`

Marks this account interested in the event the dialog shows, or
no longer interested in it, while the event is still to come.
