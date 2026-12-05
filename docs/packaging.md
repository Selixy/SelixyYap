# Packaging and releases

How the Linux and Windows releases are made and published. Building and
checking SelixyYap for development is in [building](building.md).

## Linux AppImage

`scripts/build-appimage` makes the Linux release in `target/dist/linux`:
`SelixyYap-VERSION-x86_64.AppImage`, its `.zsync` file, the source snapshot and
`SHA256SUMS.txt`. All four go on the release page. AppImageUpdate, and AppImage
managers such as Gear Lever, find a newer release through the `.zsync` file,
named by the update information in the runtime:
`gh-releases-zsync|Selixy|SelixyYap|latest|SelixyYap-*-x86_64.AppImage.zsync`.
The first build compiles every dependency in the Nix sandbox; packing takes
about 10 seconds after that.

Nix builds the binary, `nix/package.nix`'s Discord-only release build, and
`nix/appimage.nix` puts it in an AppDir with the desktop file, the icons and
the AppStream metainfo, `packaging/linux/dev.selixy.SelixyYap.metainfo.xml`.
It sets the binary's interpreter to `/lib64/ld-linux-x86-64.so.2` and removes
Nix's RUNPATH, so the binary runs on the host's loader, glibc and libstdc++, as
one built on a distribution would. That's what lets the host's GPU driver,
Mesa or NVIDIA's, load into it: a driver needs the glibc it was built for, and
NVIDIA's must match the kernel module, so neither can come in the AppImage.
Nothing else is bundled either. Besides the C and C++ runtimes, the binary
links only GLib, PulseAudio's client, libxcb and libxkbcommon, which every desktop has, and it
loads EGL, Vulkan, Wayland, X11 and PipeWire at runtime.

The derivation fails if the binary links anything else, or asks for a glibc
newer than 2.39 or a libstdc++ newer than GCC 14's. That covers Ubuntu 24.04,
Fedora 40, Debian 13 and anything newer. nixpkgs' glibc is newer than that, so
a nixpkgs update can raise what the binary asks for. Raise the floors in
`nix/appimage.nix` only knowing which distributions that drops. Older ones,
such as Ubuntu 22.04, would need a build against their own glibc.

`scripts/package-linux.py`, which runs in the development shell, with
squashfs-tools and zsync added from the shell's nixpkgs, adds the
licenses and notices, `THIRD-PARTY.json`, `SOURCE.txt` and `BUILD.json` to
`usr/share/doc/selixyyap`, as the Windows package has them, through the helpers
in `scripts/release_package.py` that both packaging scripts use. Then it
packs the AppDir with mksquashfs
(zstd level 19, 1 MiB blocks, fixed owners and times, so the same AppDir packs
to the same file) behind AppImage's official type-2 runtime, pinned by hash.
The runtime is static: it mounts the image with FUSE 3's `fusermount3` and
needs no libfuse, and `--appimage-extract-and-run` runs it without FUSE at all.
The flake sees only the files Git tracks, so add a new file under `nix/` or
`packaging/` before building.
The Nix build's source (`nix/package.nix`) lists the folders it copies; the
workspace's members outside `crates/`, such as `testing/hosts` and the two files
its binaries name, are in that list because Cargo reads every member's manifest.
`Cargo.lock` must hold every package the workspace's features and dev-dependencies
resolve to (GPUI's `backtrace`, `git2` for the tests' `test-support`), or the
offline vendor set can't resolve them: commit the lock after a local build changes it.

Screen sharing hasn't been tried from the AppImage.

### Older distributions

The glibc floor is what keeps the AppImage off Ubuntu 22.04 (glibc 2.35),
Debian 12 (2.36), RHEL 9 (2.34) and their kin. Two ways down, neither done:

- Build the release binary against an old glibc rather than nixpkgs': in a
  container of the oldest distribution to support (`ubuntu:22.04`, or
  `quay.io/pypa/manylinux_2_28` for 2.28), with rustup's toolchain, Clang and
  the headers of the libraries `nix/native.nix` lists. libwebrtc's prebuilt
  archive asks for glibc 2.31 and libstdc++ from GCC 10 at most, so it fits;
  the C++ parts compiled here would need that container's libstdc++ too, or
  a static one (`-static-libstdc++`), since the host's may be older than the
  compiler's. The derivation's floors would move to that container's.
- Keep Nix and link against an older glibc through `zig cc` as the linker
  (`cargo-zigbuild`, target `x86_64-unknown-linux-gnu.2.28`). That handles Rust
  and C, not libwebrtc's and the vendored C++ code's libstdc++, which would
  still need a static libstdc++.

Either way, GPUI's Vulkan renderer needs a Vulkan 1.1 driver, which rules out
some old GPUs whatever the glibc.

### Flatpak

There is no Flatpak yet. A manifest, `dev.selixy.SelixyYap.yml`, would build on
`org.freedesktop.Platform` 25.08 with the `rust-stable` and `llvm` SDK
extensions, with every crate given as a source by `flatpak-cargo-generator`
from `Cargo.lock` (Flathub builds offline) and the libwebrtc archive by its
hash, as `nix/native.nix` pins it. The runtime has PulseAudio's client, GLib,
Vulkan, Wayland and X11, so nothing extra is bundled. Permissions it needs:
`--socket=wayland --socket=fallback-x11 --device=dri --socket=pulseaudio
--share=network`, `--device=all` for cameras, and D-Bus names for the
credential store (`org.freedesktop.secrets`), notifications
(`org.freedesktop.Notifications`) and the tray
(`org.kde.StatusNotifierWatcher`). Screen sharing and the global keybinds
on Wayland already use portals. In a Flatpak, the desktop entry, the `discord://`
handler and starting at sign-in come from the manifest and the Background
portal, not from `crates/common/desktop/register`, which would have to stand
aside when `FLATPAK_ID` is set, as the updater already does.

## Arch Linux packages

`packaging/arch/PKGBUILD` builds the Discord-only release from source with
Arch's toolchain, as `nix/package.nix` builds it: `cd packaging/arch && makepkg
-si`. It clones the tag of its `pkgver`, which `scripts/set-version` sets to a
stable version, so run `scripts/set-version 0.2.0` before committing and
tagging `v0.2.0`. The tag's commit holds the PKGBUILD, which can't hold its own
checksum, so that source has none; the libwebrtc archive keeps its own.
Nothing builds this PKGBUILD automatically: build it in a clean
`archlinux:base-devel` container before a release, about 6 minutes from cold.

The releases carry a package of their own binary instead. `scripts/package-arch`,
run after `scripts/build-appimage`, packs the AppImage's binary, desktop file,
icon, metainfo and notices into `selixyyap-VERSION-1-x86_64.pkg.tar.zst` beside
it, through `packaging/arch/release.PKGBUILD`, and adds it to
`SHA256SUMS.txt`. It's the AppImage's binary, which runs on the host's loader
and libraries, so the two packages can't differ. The script runs makepkg in an
`archlinux:base-devel` container with Docker, then installs the package there
and runs `selixyyap --smoke-test`, in about 20 seconds. A nightly's version
becomes `0.2.0nightly.20261020.5`, which pacman sorts after 0.1.0 and before
0.2.0, as SemVer sorts the nightly; with a dot before `nightly`, pacman would
sort it after 0.2.0. `sudo pacman -U` installs the file or its link; there's no
repository, so `pacman -Syu` doesn't update it.

## Nightly releases

Releases are built locally, but a nightly of `main` builds on GitHub: Actions,
Nightly, Run workflow. `.github/workflows/nightly.yml` names it after the next
minor version, the day (UTC) and the workflow's run number, such as
`v0.2.0-nightly.20261020.5`, and titles it as the stable releases are, with the
commit: `SelixyYap 0.2.0-nightly.20261020.5 (396abe2)`. The run number puts two
nightlies of one day in order, as a commit hash wouldn't, and gives a second
run on one commit a tag of its own. `scripts/set-version` writes that version
into `Cargo.toml` and `Cargo.lock` before building, so the app reports it and
the packages and `SOURCE.txt` name it. One job runs `scripts/build-appimage`
and `scripts/package-arch`, and another `scripts/build-windows` in the
Windows shell, with cargo-xwin's MSVC files and the compiled Rust dependencies
(`Swatinem/rust-cache`) cached between runs. The Linux build has no cache: it
compiles in the Nix sandbox, which can't reach one. The last job publishes the
AppImage, its `.zsync` file, the Arch package, the Windows ZIP, the source snapshot,
`SHA256SUMS.txt` and its signature by the nightly key ([Signing
releases](#signing-releases)) as a prerelease on that commit. Wine doesn't start on the
runner, so there's no installer. The release's notes list the commits since the
previous nightly, or the latest release, each with its author's GitHub account:
features and fixes by their Conventional Commit type, the rest folded away
(`.github/nightly-notes.jq`). Every nightly stays on the releases page. Both
builds zip the source snapshot with the commit's time on every file, so they
make the same file, and the release carries one. A prerelease is never
`latest`, so the AppImage's update information leaves stable installs on stable
releases, and takes a nightly AppImage to the latest stable release, not the
next nightly.

## Which build is running

Settings shows which build it's in, in two lines under its sections, and
`selixyyap --version` prints it, so a report says at once whether it comes from
a stable release, a nightly or a build from source, and whether that has a fix
or a feature. A click on the lines copies them as one line for a bug report:

```
SelixyYap v0.4.0-nightly.20261107.12 · Nightly · 59391f96 · 2026-11-07
```

The channel is Stable, Nightly, Pre-release (a release whose version has some
other prerelease part, such as `0.5.0-rc.1`) or Development build, and the
commit and its day, in UTC, follow. A development build's first line names its
commit, not the version of the release it grew from. `src/build_info.rs` makes
the text, and `build.rs` gives it the commit.

A build is a release only when its packaging says so. `Cargo.toml` holds a
stable release's version between releases too, so the version alone would call
every build from source a stable release. `scripts/build-windows`, the
`release` package in the flake (which the AppImage holds) and the Arch
PKGBUILD set `SELIXYYAP_RELEASE`; a plain `cargo run` doesn't, and is a
development build. A nightly says what it is in its version, which only the
Nightly workflow sets.

The commit comes from Git where the build runs in a checkout of this
repository. Nix's sandbox has no Git, so the flake gives it `self.rev` as
`SELIXYYAP_COMMIT`, and the commit's time as `SELIXYYAP_COMMIT_DATE`; a release
built after `scripts/set-version` has a dirty tree, and the flake's
`dirtyRev` names its commit as well. This makes Nix rebuild the program for a
new commit even when no file it reads changed. A build outside a repository,
such as a source archive, names no commit. A build doesn't look for edits to
files on top of the commit, so a development build can't say it has them.

## Newer releases

Settings' About page shows the build, as the lines under the sections do, and
says whether a newer release is out. A line under the sections tells too:
"Update available" with the release's tag, and a click opens About. About
shows what's new in that release (see below) and offers Update and restart
(when this copy can replace itself), View release, which opens the release's
page in the browser, and Skip this version, which hides that release until a
newer one comes. It also links to the website, the GitHub project and the
Discord server, each button with its mark.

The look is off until a person turns on Check for updates, so a fresh install
makes no request to GitHub. On, SelixyYap looks when it starts and every six
hours while it runs, with one request for the list of releases
(`api.github.com/repos/Selixy/SelixyYap/releases`) that carries only
`SelixyYap/VERSION` as its user agent and no account or identifier. A look nobody
asked for tells of a newer release in a notification, once for each release
(`announced_update` in `layout.json`), unless notifications are off or the
release was skipped; clicking it opens About. Check now looks once, whatever
the switch says, and doesn't notify. Nightlies count as newer only with
Include nightly builds, so a stable install isn't offered one. A build from
source is never offered an update: its version is that of the release it grew
from, so every later release would look new. A nightly is offered the stable
release that follows it.

`crates/common/desktop/update` compares versions as SemVer does and decides from the list
what to offer, in functions the tests call without a network; no screen of the
GPUI window asks for a look yet. The saved choices
are `check_for_updates`,
`update_nightlies` and `skipped_update` in `layout.json`.

It also works out how SelixyYap was installed, from the program's path and the
`APPIMAGE` and `FLATPAK_ID` variables: Scoop, Chocolatey, WinGet, the Microsoft
Store, Nix, Snap, Homebrew, Flatpak and a distribution's `/usr` are managed, and
About then says to update through that package manager.

### What's new

The text comes from the release's own description on GitHub, which the release
workflow writes: for a stable release a summary and a "What's new" list, for a
nightly the commits since the previous nightly. `update::notes_of` makes plain
lines of it: it leaves out the Install section, the folded "Other changes", the
link to the full comparison and the footer, and it takes the `feat(scope):`
before a commit line and the `by @name in <sha>` after it off. Only the newest
stable release and the newest nightly keep their text in memory. The release's
page has the rest.

### Updating itself

Update and restart is shown only when this copy can replace itself, and
installs only what a person asked for: there is no automatic install, and
About's "Install updates automatically" switch stays greyed out and off.
`crates/common/desktop/update/src/install.rs` does the work, for two installs:

- **A Linux AppImage** that the person can write to. The release's AppImage
  streams to `.selixyyap-update.part` beside the old one, hashed as it arrives.
  Unless its SHA-256 matches the release's signed `SHA256SUMS.txt` it is
  deleted. It
  then runs once with `--smoke-test` (a minute at most), so a build that
  can't start on this computer never replaces one that can. It is renamed
  over the old file, which is atomic on one filesystem, and SelixyYap
  restarts into that path. The running program keeps the old file open
  until then.
- **Windows' installer**, when `unins000.exe` is beside the program (the
  installer wrote it) and the folder can be written to. The release's
  `SelixyYap-VERSION-windows-x64-setup.exe` is downloaded to
  `%TEMP%\selixyyap-update` and checked the same way. SelixyYap quits, and a
  hidden `cmd` runs the installer with `/SILENT /SUPPRESSMSGBOXES /NORESTART
  /CLOSEAPPLICATIONS`, waits for it, starts SelixyYap again and deletes the
  installer; the installer's log stays beside it. A silent run of the
  installer starts nothing itself, so that `cmd` does. A path that holds a `%`
  or `"` is refused, as `cmd` would read it as more than a name. If `cmd`
  can't start, the old SelixyYap starts again.

Everything else is left alone, with the reason on the page: a package manager's
or Flatpak's copy (it updates it), a portable ZIP or a build of one's own, a
release without the file for this install (nightlies carry no Windows
installer, so a Windows install is offered View release for them), a release
without `SHA256SUMS.txt` or its signature, and a folder that can't be written
to. Any failure (no network, a signature or sum that doesn't match, a failed
start-up check) is shown on the page with the old SelixyYap still running and
the downloaded file removed. Cancel stops a download that is still going.
Before anything is downloaded, `crates/common/desktop/update/src/signature.rs` checks the sums'
signature, so a release someone changed on GitHub isn't installed; the sums
then catch a broken or cut-off download.

Installing a release (`crates/common/desktop/update/src/install.rs`) returns the
program or the installer it prepared, for the caller to start once the window,
the tray icon and the session are gone. Test it
with `cargo test --profile fast -p selixyyap-desktop-update`: the tests serve files from a
local HTTP server, and on Unix start a script as the AppImage.

### New tags

A setting added by an update shows a NEW tag until the person has been on its
page, and so does its section's entry in the list
(`crates/selixyyap-core/src/new_tags.rs`). Each tagged setting is listed there,
in `NEW`, with the release it first shipped in.
A setting is new when that release is newer than the version the person's
`layout.json` counts as having met (`first_version`) and they haven't left its
section since; leaving the section or closing Settings saves it as seen
(`seen_new`). A fresh install has met every setting that exists, so it sees no
tags until an update brings a setting; a layout from before the tags existed
has met 0.3.0, so everything tagged since shows. Updating over several
releases without opening Settings shows what each one added.

To tag the next new setting, add its key, page and release to the list and
mark its row in Settings' page with `self.fresh("<key>")`; a test
(`every_tagged_setting_has_its_tag`) fails if a listed setting has no tag on
a page. Remove an entry once its release is old.

## Release workflow

A push to the `release` branch runs `.github/workflows/release.yml`, which
builds at the version in `Cargo.toml` (it doesn't run `scripts/set-version`)
and publishes the release `v<version>` as the latest one, titled `SelixyYap
Bêta <major.minor>`, with short notes in French and English: the AppImage, its
`.zsync` file, the Windows installer and ZIP, the source snapshot,
`SHA256SUMS.txt` and its signature by the stable key. The first job fails when
the tag or release already exists, before anything builds, so raise the
version first. Linux builds as Nightly's does. GPUI compiles its HLSL shaders
with `fxc.exe` only on a Windows host, so Windows builds on `windows-latest`:
`scripts/build-windows` in Git Bash, with the toolchain of
`rust-toolchain.toml`, the runner's LLVM (allowed an older clang-cl than its MSVC STL asks for), a pinned NASM checked by its SHA-256, the flake's libwebrtc and the
pinned Inno Setup, whose `ISCC.exe` (`INNO_SETUP_COMPILER`) makes the
installer natively. `CARGO_HOME` stays out of the home folder, which the
executable mustn't name. Both jobs zip the same source snapshot: Git keeps LF
endings and the zip takes each file's mode from Git. The last job signs the
sums with the `SELIXYYAP_STABLE_KEY` secret, the stable key without password,
and fails if it is missing. The secret belongs to the repository's `release`
environment, which only that job declares: it deploys from the `release`
branch only and waits for the owner's approval in the Actions tab. Rulesets
keep `main` and `release` from being deleted or force-pushed, and protect the
`v*` tags. Both workflows pin every action to a full commit SHA, its version
in a comment. Run by hand (Run workflow), the workflow
builds both and publishes nothing.

## Signing releases

Every release publishes `SHA256SUMS.txt.minisig`, a
[minisign](https://jedisct1.github.io/minisign/) signature of its sums, and
Update and restart installs nothing without it. The app carries the public
keys, `packaging/keys/*.pub`, and checks with the `minisign-verify` crate. Two
kinds of key sign, and the app takes each only for its own releases:

- **Stable**, `stable.pub`, for every version that isn't a nightly. Its secret
  key is in `~/.minisign/selixyyap-stable.key` on the maintainer's machine,
  behind a password, and, without one, in the repository's
  `SELIXYYAP_STABLE_KEY` secret of the repository's `release` environment
  for the Release workflow. `stable-backup.pub` is a second key,
  kept offline apart from the first, for when that one is lost or has to be
  retired: without it, installs would have to be updated by hand.
- **Nightly**, `nightly.pub`, for nightlies only. Its secret key, without a
  password, is the `NIGHTLY_SIGNING_KEY` secret of the repository's `nightly`
  environment, which only runs from `main` may use. Whoever gets it can sign
  nightlies, which reach only the people who turned nightlies on.

The trusted comment, which the signature covers, is `selixyyap TAG
SHA256SUMS.txt`, and the app requires the tag of the release it is
installing, so one release's signed sums can't stand in for another's.

The Nightly and Release workflows sign their own sums. A stable release built elsewhere is signed on the
maintainer's machine once its sums are final, with `scripts/sign-release DIR
TAG`, which asks for the key's password and checks the signature against the
keys in `packaging/keys`. Built elsewhere, say by a workflow that leaves a
draft release, the release is signed the same way: download its
`SHA256SUMS.txt`, sign it, upload the signature and publish.

A new key is made with `minisign -G -p packaging/keys/NAME.pub -s
~/.minisign/selixyyap-NAME.key`. A build trusts the keys it was built with, so
a key added now signs releases only once the builds that carry it are what
people run; a key retired from the list stops releases it signed from
installing in builds made after.

The tests sign with their own keys in
`crates/common/desktop/update/src/testdata`, without a password; `sign` there
remakes their signatures after a test
changes what it serves.

## The app icon

`packaging/icon.svg` is SelixyYap's icon: the logo in blurple, its dots in
white, so it reads on a light taskbar as well as a dark one. The tray
draws `crates/common/assets/icons/logo.svg`.

On Linux the window's app ID is `dev.selixy.SelixyYap` (`crates/common/desktop/window/`).
Wayland desktops show a window's icon only through the desktop entry of that
name, `packaging/linux/dev.selixy.SelixyYap.desktop`;
`scripts/install-desktop-entry [EXECUTABLE]` installs it and the icon for
this user, running `target/release/selixyyap` unless told otherwise. The
AppImage installs nothing, so SelixyYap run from one writes the entry and the
icon to `~/.local/share` itself before it opens its window
(`crates/common/desktop/register/src/entry/`), with Exec and TryExec naming the AppImage. It
rewrites them when the AppImage has moved, and leaves them alone when a package
has its own entry in `XDG_DATA_DIRS`, or an AppImage manager such as Gear Lever
made one that runs the same file. On X11 the window also carries the icon
itself. Notifications name the entry, so the notification server shows the
same name and icon.

On Windows, `build.rs` compiles `packaging/windows/selixyyap.rc` with `llvm-rc`,
or the Windows SDK's `rc.exe` where there is none,
and links the icon into `selixyyap.exe`, for Explorer and shortcuts; the window
loads it from there for its title bar and the taskbar, each at the size
Windows draws it. After changing `icon.svg`, run `scripts/make-windows-icon`
to draw `selixyyap.ico` again.

## Platforms

What depends on the operating system, and where each stands. The code keeps
a `none` or `unsupported` module for a platform it doesn't handle, so a build
for one compiles and that part does nothing.

| Area | Linux | Windows | macOS |
| --- | --- | --- | --- |
| Window, GPU, text (GPUI) | Vulkan (Blade), Wayland and X11, cosmic-text | Direct3D 11, DirectWrite | Metal, Core Text, in GPUI; untried |
| Credential store (`keyring` v1) | Secret Service over D-Bus | Credential Manager | Keychain; untried |
| Notifications (`desktop/signals/notify`) | D-Bus notifications | WinRT toasts | none |
| Tray (`desktop/signals/tray`) | StatusNotifierItem | `Shell_NotifyIcon` | none |
| Voice, sounds (`playback/audio_io`) | PulseAudio client | WASAPI | none: `unsupported` |
| Cameras (`media/camera`) | libwebrtc (V4L2) | libwebrtc, DirectShow | none |
| Go Live | portal on Wayland, X11 capture | libwebrtc capture, WASAPI loopback | none |
| Global keybinds (`desktop/input/keybinds`) | GlobalShortcuts portal, X11 | keyboard hook | none |
| Clipboard (`desktop/input/transfer`) | Wayland and X11 | Win32 | `arboard` fallback, text and images |
| `discord://` links, start at sign-in (`desktop/register`) | desktop entry, XDG autostart | registry (installer and app) | none |
| Opening links (`common/client/browser.rs`) | `xdg-open` | `webbrowser` | `webbrowser` |
| Fonts | bundled in `crates/common/assets` | bundled | bundled |
| Data and log folders (`directories`) | XDG | `%LOCALAPPDATA%` | `~/Library/Application Support`; untried |
| Updating itself (`desktop/update`) | AppImage | Inno Setup installer | none |

The Windows column is built by cross-compiling and has been tried under Wine
([Windows](windows-beta.md)); whether each part works on a real Windows 10 or
11 PC has to be checked there.

## macOS

Nothing builds for macOS yet. What a release would take:

- **A Mac to build on.** Apple's SDK may only be used on Apple hardware, so
  cross-compiling from Linux (osxcross) is out for releases. GitHub's
  `macos-15` runners (Apple silicon) are free for public repositories and
  build both `aarch64-apple-darwin` and `x86_64-apple-darwin`, joined by
  `lipo` into one universal binary. libwebrtc needs LiveKit's
  `webrtc-mac-arm64-release` and `webrtc-mac-x64-release` archives, as
  `nix/native.nix` pins the Linux one.
- **The code.** GPUI runs on macOS itself, but `vendor/gpui`'s patches have
  only been built for Linux and Windows. Missing on SelixyYap's side: audio
  (Core Audio for `playback/audio_io`, or libwebrtc's own device module), the
  camera (AVFoundation through libwebrtc), Go Live (ScreenCaptureKit), the tray
  (`NSStatusItem`), notifications (`UNUserNotificationCenter`, which needs a
  signed bundle), global keybinds (a `CGEventTap`, behind the Accessibility
  permission), the `discord://` handler (`CFBundleURLTypes` in `Info.plist`)
  and starting at sign-in (`SMAppService`). Each goes where its `none` module
  is now.
- **The bundle.** `SelixyYap.app` with its `Info.plist`, an `.icns` made from
  `packaging/icon.svg`, the camera and microphone usage strings, then a
  `.dmg`.
- **Signing and notarization.** An Apple Developer Program membership, 99 USD
  a year, gives a Developer ID Application certificate. The bundle is signed
  with the hardened runtime (`codesign --options runtime`, with the
  entitlements for the microphone and camera), sent to `xcrun notarytool`,
  and the ticket stapled. Without it Gatekeeper refuses the app on a double
  click. On a runner, the certificate and an App Store Connect API key are
  secrets of the release environment.
- **Updating itself.** A new kind of install in `desktop/update`: download the
  signed `.dmg` or a zip of the bundle, check it as the others are, and swap
  the bundle.

The bundle, signing and a release job are a few days' work; the platform code
listed above is the larger part, voice first.
