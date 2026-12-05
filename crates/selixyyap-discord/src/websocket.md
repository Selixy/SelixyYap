# `websocket.rs`

Opening WebSockets to Discord: linking, the gateway and voice. They trust
the certificates the system trusts, as HTTPS requests do, so a CA added
for a reverse proxy works for both.

## `connect`

Opens a WebSocket to `request`.

## `config`

The one TLS setup every socket shares: on Linux, making it reads and parses
the system's certificates. Without one, every reconnect would.
