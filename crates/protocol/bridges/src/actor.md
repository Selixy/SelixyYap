# `actor.rs`

The sidecar's actor, one beside Matrix's and Discord's in the chat loop:
it owns the process and what it says of the conversations, and wakes only
when the sidecar speaks or a restart is due.

## `LONGEST_WAIT`

The longest the sidecar waits before it is started again.

## `STABLE`

A sidecar that ran this long before it stopped starts the waits over.

## `BATCH`

Lines taken in one go before the lists go out.

## `Pending`

What to do with a reply when it comes.

## `Pending::Send`

`local` is the id of the message shown while it is sent.

## `Config`

Where things are, apart from the machine's own: tests set all three.

## `Wake::Closed`

A messenger's program closed its stdout.

## `Pending::network`

The messenger a request was asked of, from its room or its network.

## `Bridges::sidecars`

One program per messenger that is linked or being linked, while its plugin is on.

## `Bridges::ids`

Request ids are unique across the programs, so a reply finds its request.

## `Bridges::trusted`

The conversations this account wrote in, which download files by themselves.

## `Bridges::choices`

What the person chose for a conversation's files, over every rule.

## `Bridges::sidecar_trusted`

The conversations the sidecar trusts: a contact's, a group of old.

## `Bridges::protect`

Files of conversations not trusted wait for their button.

## `Bridges::announced`

The trusted conversations the window was last told of.

## `Bridges::locals`

Messages shown while their send is under way, counted.

## `Bridges::began`

When the window began, in Unix seconds: what was sent before is not news.

## `Bridges::new`

Starts the sidecar at once when a messenger is linked, and not otherwise.

## `Bridges::request`

Whether the messenger's program took the request.

## `Bridges::spawn`

Starts the messenger's program if it isn't running and its plugin is
on; whether it runs.

## `Bridges::spawn_all`

Starts the programs of the linked messengers whose plugins are on.

## `Bridges::start`

Whether the messenger's program was started; false when its plugin is off.

## `Bridges::programs`

The programs of the messengers that are on, by plugin.

## `Bridges::plugins`

The plugins changed: the programs of the messengers whose program is another
stop, then start when the account is linked. The conversations of a messenger
that is off leave the lists.

## `Bridges::closed`

A messenger's program closed: what it was asked is not answered, and
it starts again with the others. One that was stopped on purpose, or already
replaced, does not.

## `Bridges::again`

Plans another start, after longer waits each time it fails.
