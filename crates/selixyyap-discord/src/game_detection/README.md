# crates/selixyyap-discord/src/game_detection

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `catalog.rs`

The games Discord detects, from its /games/detectable, kept on disk as a
compact list of this platform's executables and Steam ids. Memory holds
only a hash of each executable's file name: a process whose name has one
has the list read again for that name's rules, which are kept after.

#### `MAX_AGE`

How often the list is asked for again. An unchanged list costs only an
answer that it's the same.

#### `KEPT_NAMES`

The most file names whose rules are kept. Few running programs have a
name the list knows; past this many, the kept rules start over.

#### `Executable::rule`

The path the rule matches the end of, and its lowercase file name.

#### `Found`

What a read of the list found: rules by file name hash, and games by
Steam id.

#### `Catalog::file`

The compact list, read again for the names a scan finds.

#### `Catalog::names`

Hashes of the lowercase file names the list has rules for, and of
those whose rules need the command line; both sorted.

#### `Catalog::kept`

The rules read for a file name, by its hash: none if it has none.

#### `open`

Opens a list, refusing one too big to be Discord's.

#### `Catalog::look_up`

Reads the list once, for the rules of these file names and the games
of these Steam ids.

#### `Catalog::prepare`

Has the rules for the file names of these paths read, all at once,
so matching them doesn't read the list once for each.

#### `Catalog::steam_games`

The games of these Steam ids, from one read of the list.

#### `file_names`

The lowercase file names a path may match by: on macOS, also its app
bundle's.

#### `age`

How long ago the list at `path` was fetched, or found unchanged.

#### `etag_file`

Where the CDN's version of the list at `cache` is kept.

#### `Refreshed`

What asking for the list again found.

#### `refresh`

Downloads and compacts the list off the runtime, replacing the cache only
once the whole answer proved valid; a failure leaves the earlier list.
With `revalidate`, the cache holds the list the CDN's version kept
beside it names, and an unchanged list isn't downloaded again.

#### `compact`

Writes the compact list from a download and learns its names, one game
at a time. The download stays readable until validation finishes, and a
bad response never replaces the cache. Without a cache file, the list
goes to a file that's gone once the catalogue is.

### `custom_games.rs`

The games this device names itself, which the desktop sets from its
settings. They're the device's, not an account's, so every session shares
them, and a change reaches the detection running.

#### `CustomGame`

An executable, by file name or full path, and the game to show for it.

### `steam.rs`

Installed Steam games supply native Linux/macOS names even when Discord's
catalogue only has a Windows executable. Manifests are read at most once a
minute, never by walking installed game files.

#### `REDISTRIBUTABLES`

Steamworks Common Redistributables, which Steam installs beside games.

#### `Steam::manifests`

The games the manifests list: their Steam id, where each is
installed and its manifest's name.

#### `Steam::installed`

Where each is installed and the game it is, the most specific first.

#### `pairs`

Valve's text KeyValues: consume quoted key/value pairs without interpreting
strings as code, and handle the escaped paths Windows manifests use.

#### `Steam::load`

The games installed now, unless they're those of `earlier`. Only a
change has the catalogue read, for the games Discord knows by id.

A manifest must not turn an arbitrary parent directory into
a game match. Install directories are single path components.
