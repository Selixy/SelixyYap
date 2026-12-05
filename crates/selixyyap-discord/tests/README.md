# crates/selixyyap-discord/tests

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `server_parse.rs`

Times parsing servers from guild objects, as READY and GUILD_CREATE give
them, and counts the allocations. Ignored: run it with the measure profile,

```sh
cargo test --profile measure -p selixyyap-discord --test server_parse -- --ignored --nocapture
```

and `SERVER_PARSE_READY=ready.json` reads a READY payload's `d` from a file instead.

#### `counted`

Allocations and bytes asked for while `f` runs.

#### `Lcg`

A deterministic shuffle's random numbers.

#### `guild`

A guild with `count` channels, a tenth of them categories (at most 50,
Discord's cap) and a fifth of the rest voice channels, in a shuffled
order, with `threads` active threads this account joined, and 50 roles
and 50 emoji, as the guild it builds has.

#### `time`

Median, lowest and highest of 15 batches, per call, of each of `runs`
taken in turn, a batch lasting about 30 ms.

#### `channel_update`

A CHANNEL_UPDATE in a 500-channel server whose published snapshot shares
it, as the tracker's `Arc::make_mut` meets it: the server's copy, then
`put_channel`; and the same without a snapshot.
