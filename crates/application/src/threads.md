# `threads.rs`

A Discord channel's list of its threads, as its header's Threads button
opens it in Discord's client: the active threads this account is in,
the other active ones, then older, archived ones, a page at a time, or
the threads a search of their names finds. The active ones are the
server's, as its snapshot shares them; only the archived pages and a
search's results are kept, and only while the list is open.

Starting a thread, from a message's menu, the list or the composer's
menu, opens Discord's "New Thread" form beside the channel, in place of
its member list: a name, whether it's private, and the first message,
which SelixyYap sends once the thread opens beside the channel.

## `THREAD_PAGE`

How many archived threads a page holds, as Discord's client asks.

## `THREAD_NAME_LIMIT`

The longest a thread's name may be, in characters.

## `DEFAULT_NAME`

How long a name Discord's client makes from a message may grow before
it's cut.

## `ThreadFrom`

Where in Discord's client a thread starts, which it tells Discord.

## `ThreadFrom::Message`

A message's menu.

## `ThreadFrom::List`

The list of threads' Create button, or its empty list's.

## `ThreadFrom::PlusButton`

The composer's + menu.

## `NewThread`

Discord's "New Thread" form, while it's open beside its channel.

## `NewThread::room`

The channel's room id.

## `NewThread::message`

The message it starts from, by item, if any.

## `NewThread::default_name`

What an empty name becomes: one made from the message, as Discord's
client makes it; empty without one, when a name is required.

## `NewThread::body`

The first message, which SelixyYap sends once the thread opens.

## `NewThread::can_private`

The form offers a private thread, and offers only that.

## `NewThread::leaving`

Closing it asks first, as something was written.

## `ThreadList`

A channel's list of its threads, while it's open.

## `ThreadList::room`

The channel's room id.

## `ThreadList::archived`

The archived threads loaded, in Discord's order.

## `ThreadList::more`

Discord has more archived threads after them.

Loads the next page of archived threads, unless one is on its way,
there are no more, or a search shows.

## `ThreadList::next`

Where the next page starts.

## `ThreadList::loading`

A page is on its way.

## `ThreadList::search`

A search of the threads' names, while it shows.

Searches the threads' names; an empty query shows the list again.

## `ThreadSearch`

A search of a channel's threads by name.

## `ThreadSearch::found`

What it found, in Discord's order, or why it failed; `None` while
it's on its way.

## `ThreadList::open`

A list of a channel's threads, by room id, that loads its archived
ones with `archived`, from the first page.

## `ThreadList::came`

Takes a page, if it's the one asked for.

## `ThreadSections`

What a list of threads shows, as Discord's client groups it.

## `ThreadSections::joined`

Active threads this account is in, then the other active ones, each
with the newest message first.

## `ThreadSections::older`

Archived threads, the newest message first.

## `AppState::threads_channel`

The channel whose threads the header's Threads button lists: the
open Discord server text or announcement channel, or the channel of
the open thread; not a forum.

## `AppState::thread_list`

The list of threads on screen.

## `AppState::new_thread`

The "New Thread" form beside the open channel.

## `default_thread_name`

The name Discord's client gives a thread started from a message whose
name was left empty: its embed's title, else the first line of its
text, each cut near 40 characters, else "Thread".

## `Application::close_threads`

Closes the list of threads, which forgets what it found.

## `Application::search_threads`

Searches the threads' names, as Enter in the list's search does; an
empty query shows the list again.

## `Application::more_threads`

Loads the next page of archived threads, as the list does when
scrolled near its end.

## `Application::threads_came`

Takes a page for the list on screen, or for the forum, if it's the
one it asked for.

## `Application::thread_sections`

The list of threads on screen, by section: the active ones from the
server as its snapshot shares it, the archived ones Discord gave
with those the snapshot knows were archived since, as Discord's
client merges them. `None` while no list shows.

## `Application::sections`

A list's threads by section, as [`Self::thread_sections`] gives
them.

## `Application::thread_starts`

Which threads this account may start in a Discord server's text or
announcement channel, by room id, as Discord's client decides:
public ones with Create Public Threads and Read Message History,
private ones with Create Private Threads, in a text channel only.

## `Application::can_start_threads`

Whether a thread can start from the open channel's messages, which
their menus offer.
