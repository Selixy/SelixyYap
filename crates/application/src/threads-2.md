# `threads.rs` (2)

## `Application::open_new_thread`

Opens the "New Thread" form beside a channel: the open one, or for
the list of threads, its channel, which opens if a thread of it
shows. From a message, by item, it's a public thread named after it
unless named; otherwise it needs a name, and may be private. The
channel composer's text moves into the form's first message.

## `Application::write_new_thread`

Writes the form's name, as a single line of at most
[`THREAD_NAME_LIMIT`] characters, or its first message.

## `Application::create_thread`

Starts the thread the form describes, as its Create Thread does,
unless it lacks a name or a first message.

## `Application::close_new_thread`

Closes the form, as its close button does, asking first when
something was written in it; with `sure`, closes it anyway.

## `Application::thread_started`

The thread started: it opens beside its channel, now if it lists,
as Discord tells of it before answering, else once it does; the
form's first message goes into it once its timeline has come.

## `Application::known_threads`

The threads of a channel, by room id, that the server's snapshot
knows and this account may see.
