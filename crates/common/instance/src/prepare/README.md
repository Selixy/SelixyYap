# prepare

Les préparatifs communs aux deux programmes. La TLS et les fichiers Discord restent dans `selixyyap-core` (`init_tls`, `keep_discord_files`), que chaque programme appelle.

## Qui fait quoi

- `identity.rs` : `APP_ID`.
- `memory.rs` : `fix_mmap_threshold`.
- `logging.rs` : `init_logging`.
- `stream.rs` : `run_stream_worker`, avec la feature `discord`.

## Notes des fichiers

### `identity.rs`

#### `APP_ID`

The window's app ID on Linux, and the name of its desktop entry and
icon; keybinds' portal session goes by it too.

### `memory.rs`

#### `fix_mmap_threshold`

glibc maps a block of 128 KiB or more on its own and unmaps it when freed,
but each such free raises that threshold to the block's size, up to 32 MiB:
after the first decoded picture, every later one stayed in the heap. With a
fixed threshold and glibc's own count of arenas, SelixyYap held 9.3 MiB less in
a call than with two arenas, and 5.1 MiB less after it; see
docs/measurements/README.md. The environment's own setting wins.

The `unsafe` call is sound: `mallopt` is glibc's own function, declared with
its signature, and takes two integers.

### `logging.rs`

#### `init_logging`

Starts the log. On Windows with the `window` feature and no console, it goes
to `selixyyap.log` in the data folder `arguments` name.

#### `has_console`

Whether SelixyYap's output reaches someone: a file or pipe it was given, or
the console it was started from, which it joins. A Windows program
without a console of its own gets neither when opened from Explorer. The
`unsafe` calls take no pointers of ours.

#### `data_directory`

The folder SelixyYap keeps its files in, which holds the log without a console.

### `stream.rs`

#### `run_stream_worker`

Runs the streaming process the core starts from the running program, when the
first argument asks for it; every program must call it before anything else.
