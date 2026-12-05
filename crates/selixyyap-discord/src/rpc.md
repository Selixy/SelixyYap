# `rpc.rs`

Linux Discord RPC over IPC, for games and tools using discord-rpc/arRPC.
Protocol: https://docs.discord.food/topics/rpc#ipc-transport.
Only local Rich Presence is exposed; account/voice control needs OAuth2
and is deliberately unsupported here.

## `KEPT_IMAGES`

The most image addresses a client's images are kept for: a music player
shows a new cover with each song.

## `Socket`

The lock coordinates SelixyYap processes; probing the socket also respects
Discord and other RPC servers, which do not take our lock.

## `external_lookup`

The media proxy's names for image addresses, as `mp:` asset keys.

## `normalize`

RPC uses seconds for timestamps and asset names; the Gateway needs
milliseconds and asset ids. Select fields so callers cannot inject a
custom status, another application id, or internal gateway metadata.

## `converted[key] = json!(if seconds < 1_000_000_000_000 {`

Some modern SDKs already send milliseconds.
