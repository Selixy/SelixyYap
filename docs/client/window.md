# The window and the desktop

## Building and running

A plain build makes the `selixyyap` executable: the GPUI window with Discord and
the messengers' sidecar support.

```sh
nix develop path:./nix --command cargo build --profile fast
target/fast/selixyyap --preview
```

`selixyyap-gpui`, the binary of `crates/gpui/app`, runs the same window.

- `--data-dir PATH` uses another data folder; `--preview` opens local sample
  conversations without connecting to a network; `--background` starts in the
  system tray with a saved session; a `LINK` opens a Discord server, channel,
  message, profile or invite link.
- `--release-discord-links` gives `discord://` links back to the app that had
  them, as uninstalling does; `--smoke-test` checks the linked stack without
  signing in; `--audio-devices` lists the audio devices and cameras;
  `--version` prints which build this is; `--stream-worker` is the process that
  Go Live and video playback run in.

`SELIXYYAP_LOG=debug` raises the log's level. Under the private test display,
`scripts/ui-session start --bin target/fast/selixyyap` runs a built binary on
the preview.

## The desktop

What the system gives the window lives in `crates/common/desktop/` and the
window's own use of it in `crates/gpui/app/src/system/`:

- the tray and the notifications: `signals/`;
- the single instance and the links a later start hands over:
  `crates/common/instance`; at each start outside the preview `selixyyap` also
  installs the desktop entry and keeps the link handler and the autostart entry
  pointing at this executable (`register/`);
- the global keys, the clipboard's pictures and the dropped files: `input/`;
- the window's icon, place and memory: `window/`;
- the rules for sounds, notifications, closing and place: `policy/`;
- the updates, checked, downloaded, verified and installed by
  `selixyyap-desktop-update`, which the title bar's green icon shows
  (`crates/gpui/app/src/system/signals/updates/`, [Newer
  releases](../packaging.md#newer-releases)).

## The notice

One notice at a time sits at the top of the window, right of the server rail
and over the channel list and the conversation, where Discord's client puts its
`notice` bar: the kit's `Notice` (`crates/gpui/kit/src/elements/notice/`), drawn by
`Notices` (`crates/gpui/zones/signin/src/account/`).

- After Discord ends the call because the account joined voice on another
  client (`voice::State::remote_disconnect`, set by the core on
  `VoiceElsewhere`), the warning notice says so with Reconnect, which joins
  that channel again, and the close button. Joining any call clears it.
- Otherwise the core's own notice (`AppState::notice`: an error or a wait) shows
  in the danger colours, its close button dismissing it.

Discord shows no notice while the gateway is down; the account's connection
lives elsewhere, as in its client.

## The connecting screen

While Discord's gateway session is not established, the window covers itself
completely (including the title bar) with the web client's connecting screen
(`crates/gpui/app/src/window/connecting/`), as the web client does whenever its
socket is trying to connect (`GatewayConnectionStore.isTryingToConnect` and not
`isConnected`):

- when it shows: the core sets `AppState::discord_connecting` from the
  snapshot's status, `Connecting` (before `READY`, at start and on each new
  session) or `Reconnecting` (after the session ended, while waiting to try
  again), and the gateway's own resume: when the connection drops, the gateway
  sends `RESUMING` before it tries to resume, the snapshot goes back to
  `Connecting` until `RESUMED`. A login Discord refused (`Offline`) does not
  show it, nor does the preview.
- what it shows: the `--background-gradient-lower` ground, the spinning logo
  (Discord's dark loading video `7ba7fcf2c4710bb7.webm`, 200 × 200), "Did you
  know" and one tip picked at random among the web client's plain tips each
  time it appears (the tips with a key, a link or a bold word are left out),
  lifted by 20 px; after 10 s the "Connection problems? Let us know!" bar
  slides up from the bottom (200 ms) with its "Tweet Us"
  (twitter.com/discord_support) and "Server Status" (discordstatus.com) links.
- it fades in and out in 200 ms; it shows without fading at start.
- the animation is an animated WebP decoded when the screen appears and
  dropped from memory and from the GPU's atlas 200 ms after it leaves: while
  hidden it costs nothing and nothing redraws; while shown GPUI redraws it
  frame by frame (30 per second) only while the window is active.
