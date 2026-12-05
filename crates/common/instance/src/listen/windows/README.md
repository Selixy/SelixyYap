# windows

L'écoute par un évènement nommé.

## Qui fait quoi

- `name.rs` : le nom de l'évènement du dossier.
- `ask.rs` : `ask`.
- `listener.rs` : `Listener`, sa création et sa fin.
- `thread.rs` : le fil qui attend l'évènement.

## Notes des fichiers

A named auto-reset event for the folder: a later start sets it, and the
first SelixyYap's thread, waiting on it, shows the window. A second,
unnamed event stops the thread before a restart starts the next process.

The `unsafe` calls pass handles this module created or opened, null checked
before use, and a name ended by a zero.

### `name.rs`

#### `name`

The event's name: `Local\selixyyap-` and an FNV-1a hash of the folder's
absolute path, as Windows compares paths, without case.

### `listener.rs`

#### `Listener`

The two events, as addresses a thread can take.
