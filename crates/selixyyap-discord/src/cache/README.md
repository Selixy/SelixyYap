# crates/selixyyap-discord/src/cache

## `saved_notice.rs`

Relit l'avis d'un message enregistré. Un salon se lit d'un bloc : un seul
enregistrement refusé perdrait tout le salon. L'annonce de fin de sondage
s'écrivait `"PollResult"`, sans résultat ; elle se relit avec un résultat
vide, que le prochain chargement depuis Discord remplace.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `sealed.rs`

The kept files' encryption: XChaCha20-Poly1305 in chunks, as the STREAM
construction seals them, so a file is written and read as it goes rather
than held whole in memory, and one cut short or changed doesn't read.
Each chunk opens on its own, so an animation's frames are read from
anywhere in its file.

A file is [`MAGIC`], the login it belongs to, the nonce's random prefix,
then the chunks: each [`CHUNK`] bytes and its tag, the last shorter,
perhaps empty. The login is a hash of the token, so it's written plain,
and a refreshed login is written over it in place.

#### `Key`

The key the files are encrypted with, kept in the OS credential store.

#### `MAGIC`

How each file starts, and which version of this it is.

#### `LOGIN`

The login's hash, in hex.

#### `PREFIX`

XChaCha20's 24-byte nonce, less STREAM's counter and last-chunk flag.

#### `CHUNK`

How much is sealed at once.

#### `is_sealed`

Whether `file` starts as one sealed here does. One from before SelixyYap
encrypted them doesn't.

#### `seal`

Writes what follows to `out` sealed with `key`, as `login`'s.

#### `Sealing`

Seals what's written to it a chunk at a time; [`Sealing::finish`] seals
the last.

#### `Sealing::finish`

Seals the last chunk, and gives back what it wrote to.

#### `open`

Opens `file` with `key`: the login it belongs to, and what it holds as
it's read.

#### `chunks`

What a sealed file of `size` bytes holds: how long it is, and in how many
chunks. None when it's too short to be one.

#### `length`

How long what a sealed file of `size` bytes holds is.

#### `Opening`

What a sealed file holds, opened a chunk at a time as it's read, from
wherever it seeks. A chunk changed fails to read, and so does the end
of one cut short.

#### `Opening::length`

How long what it holds is, and in how many chunks.

How long what it holds is.

#### `Opening::last`

The size of the last chunk, sealed.

#### `Opening::open`

The chunk `chunk` holds, opened.

#### `Opening::position`

Where it reads next, in what it holds.

#### `relabel`

Writes `login` over `earlier` at the start of `file`, if it's there.
