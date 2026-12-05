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
  `selixyyap-desktop-update`, which no screen shows yet.
