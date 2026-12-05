# Development

How to build SelixyYap, try it, and test it locally. [Building](building.md)
covers the toolchain, Cargo features and packaging in depth; the
[architecture](architecture.md) shows how the code fits together.

## The development shell

On NixOS, or anywhere with Nix, enter the pinned environment from the project
folder:

```sh
nix develop path:./nix
cargo run --locked
```

`path:./nix` also works before files are tracked and keeps Cargo output out of
the Nix source snapshot. Run the `cargo` commands below inside the shell;
[the shells](building.md#shells) says what each one provides. Local work
builds with `--profile fast`.

```sh
scripts/check --fast
cargo build --locked --release
```

`scripts/check` enters the Nix shell itself when Nix is installed; [building](building.md#checks)
lists what it covers.

## Try the UI without an account

```sh
nix develop path:./nix --command cargo run --locked -- --preview
```

Use the upper-left DM button for direct messages. Server buttons sit below it;
the sidebar shows only the selected server's channels. Filter that list, and
send local preview messages with Enter or the Send button. Preview messages
disappear when you leave the preview. Its sample servers, channels and messages
are translated texts (`preview.*`), read in the interface language when the
preview starts. The sample server shows a reply, reactions, a poll, a picture
drawn by the program, unread channels, presences and people in a voice channel. Normal launch restores your saved session.
Use `--data-dir PATH` for a separate test session.

Closing the window leaves SelixyYap running in the system tray, with any call,
where its icon opens it again or quits; without a tray it quits SelixyYap
([the tray](tray.md)). For SelixyYap's icon on its window and in the launcher,
run `scripts/install-desktop-entry` once after a release build
([the app icon](packaging.md#the-app-icon)).

`scripts/ui-session start` runs SelixyYap on a private display
([seeing the app](building.md#seeing-the-app)).

## Languages

The window reads in English, German and French. A new text is written in
English inside `tr("...")`; `scripts/i18n update` then `scripts/i18n check`
keep the translations in step ([languages](i18n.md)).

## Windows

Build the Windows packages from this Linux checkout:

```sh
nix develop path:./nix#windows --command scripts/build-windows        # Discord release
```

The ZIP and an installer appear in `target/dist/discord`. See the [Windows guide](windows-beta.md) for
two-machine checks, and [building](building.md#windows) for the options and
native Windows prerequisites.

## Measurements

Memory is a product goal. The [resource measurements](measurements/README.md)
record their workloads and limits, and how to repeat them.
