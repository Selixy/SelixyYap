# `lib.rs`

SelixyYap's application state and native network services, independent of the UI.
Discord is the `discord` Cargo feature.

## `pub use selixyyap_discord;`

The Discord protocol, for clients that hand the application Discord's
state themselves, as the UI's tests do.

## `init_tls`

Install the TLS provider before starting Matrix or calling services.

## `default_directory`

Where SelixyYap keeps its sessions and local settings unless given --data-dir.

## `keep_discord_files`

Keeps the cookies Discord sets, and the account as last seen, in `root`
across restarts. A missing `root` is made readable only by its owner
first, as the Matrix session store asks of it; the caches' folders
would otherwise make it with the default permissions.

## `check_build`

Check linked native services without a session, network request or audio device.

## `check_opus`

Encodes a tone with Opus and decodes it again. Discord calls' Opus is the
libopus inside libwebrtc's archive, called directly, so this checks it
links and works on each platform.
