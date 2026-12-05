# Native builds

## Shells

Three Nix shells cover the work:

- `nix develop path:./nix` is the development shell. Run every `cargo` command
  in it, as `nix develop path:./nix --command cargo ...`.
- `nix-shell --impure testing/display/shell.nix` adds Weston,
  PulseAudio, the ALSA plugins and FFmpeg to it, for the private display that
  `scripts/ui-session` starts.
- `nix develop path:./nix#windows` cross-builds for Windows; see the
  [Windows beta guide](windows-beta.md).

The repository's own `flake.nix` builds no shell, only the package that
`nix profile add github:Selixy/SelixyYap#selixyyap` installs: the Discord-only
release build, from `nix/package.nix`. It shares libwebrtc and the
system libraries with the development shell through `nix/native.nix`, and pins
the same nixpkgs in its own `flake.lock`. `nix build` puts it in `result`.
It also builds the AppDir that the [AppImage](packaging.md#linux-appimage) is packed from.
`nix/package.nix` holds one hash per Git dependency's repository and commit,
in `outputHashes`. Moving a Git dependency to another commit needs a new
hash there; a `nix build` with the old one prints it.

## Dependencies

SelixyYap pins Rust 1.97.1 and GPUI 0.2.2. Cargo.lock pins the complete Rust
graph. GPUI is patched in `vendor/`; see [dependency sources](#dependency-sources).

Every emoji SelixyYap draws, in the picker, reactions, suggestions, names and
message text, is drawn from Twemoji's pictures, the artwork Discord's client uses: `vendor/twemoji` is
`assets/72x72` from https://github.com/discord/twemoji at the revision
`vendor/twemoji/REVISION` names, under CC-BY 4.0, which asks for the attribution
`vendor/twemoji/README.selixyyap.md` gives. `crates/gpui/constants` packs them into the binary and the kit draws each emoji as its
picture; no system emoji font is used. `scripts/release_package.py` copies the
licences and attribution into each package and `THIRD-PARTY.json`. Update by
taking the new commit's files over these, as `vendor/twemoji/README.selixyyap.md`
says.

LiveKit's Rust crates must stay on the mutually compatible versions in
Cargo.lock. Do not run an unrestricted `cargo update`. Rebuild the native media
stack after an upgrade. On Linux, the Nix shell
supplies libwebrtc `webrtc-51ef663`, matching webrtc-sys-build 0.3.18. Updating
that crate requires updating the archive URL and checksum in `nix/native.nix`
(Linux) and `nix/flake.nix` (Windows) too.

The Linux environment includes ALSA, PulseAudio, fontconfig, FreeType, GLib,
Wayland, X11, Vulkan, OpenGL, OpenSSL, Clang 21, CMake, pkg-config, Protobuf
and NASM. It uses the host's graphics driver under `/run/opengl-driver/lib`. A
real display session is required to open the window. See [the
window](client/window.md#building-and-running).

The first build downloads dependencies and compiles native C++. Cargo uses every
core. On a machine with 8 GB of memory, set `CARGO_BUILD_JOBS=2` so the C++ media
bindings do not exhaust it.

Development builds omit debug symbols for dependencies; the app keeps line
tables. They optimize DeepFilterNet's crates and turn off tract-core's debug
assertions, which reject its model; see Cargo.toml. Release builds strip
symbols and use no LTO, which made both platforms' binaries bigger for no
measured speed. Use them for builds people run. The `measure` profile
optimizes like release, keeps symbols and builds incrementally. Use it for
[measurements](measurements/README.md) and profiling: `cargo build --profile
measure`. The `fast` profile has the same settings in a target folder of its
own, `target/fast/`. Use it for tests, local runs and checks: `cargo build
--profile fast` or `cargo test --profile fast`. Builds to measure then stay
apart from the ones everyday work replaces.

A plain `cargo build`, `cargo build --workspace` (`scripts/check`'s) and
`scripts/ui-session`'s build give `selixyyap-core`, the window and the binary
the same features, so after an edit only the first of them compiles: Cargo
compiles a crate once per set of features, and these three are the slowest.
Two things keep them alike. The root's `discord` feature also turns on
`selixyyap-core/default`, which `--workspace` turns on as it selects the core.
And the programs ui-session runs beside SelixyYap, `testing/tray_host.rs` and
`testing/record_host.rs`, are the package `testing/hosts`, not examples of
the root: an example builds with the root's dev-dependencies, which turn on
`selixyyap-core/test-fixtures`. Tests do build with that feature, so `cargo
test` compiles those crates once more, apart from these.

The root build script's own notes are in
[build-script.md](build-script.md).

### Dependency sources

SelixyYap patches these crates in `vendor/`, through `[patch.crates-io]` or a path
dependency in Cargo.toml:

- `webrtc-sys`: webrtc-sys 0.3.35 with a Windows link fix, capture leveling,
  remote track volume and camera capture from pooled buffers.
- `davey`: davey 0.1.4, keeping its key packages when a Go Live stream's group
  id changes, and reading a frame's overlong nonce without panicking.
- `tungstenite`: tungstenite 0.26.2, giving back the read buffer a large frame
  such as Discord's READY grew.
- `gpui`: GPUI 0.2.2, the GPUI window's toolkit, with a window option that,
  without the focus, stops asking for frames while nothing waits to be drawn (Wayland),
  and an option to keep running once the last window is closed (Linux).
- `deep_filter`: libDF, DeepFilterNet's Rust implementation, from its
  repository at `d375b2d` (crates.io has only its 0.2.5), with the model it
  builds in, ported from tract 0.21 to tract 0.23.

`vendor/x264-src` isn't a patched crate but x264's own C source, unchanged and
trimmed to what an 8-bit encoder library uses, with a build script in place of
its configure and Makefile. Go Live and the camera encode H264 with it; NASM
assembles its x86-64 code, so every shell, package and native build needs
`nasm`.

`vendor/ffmpeg-src` is FFmpeg's source trimmed to its hardware encoders
(NVENC, AMF on Windows, VA-API on Linux) and its HEVC decoder, with
nv-codec-headers', AMF's and libva's headers and configure's output for
Linux and Windows, all made by its `update.sh`, which configures Windows
with clang-cl against the MSVC runtime and SDK cargo-xwin downloads; three
patches let NVENC, AMF and VA-API change their bitrate without a keyframe.
Its build script compiles it, and NASM assembles its x86-64 assembly, with
every symbol prefixed, apart from the FFmpeg in libwebrtc, and it loads
libva, NVIDIA's driver and AMD's AMF runtime only when an encoder opens.
Its `README.selixyyap.md` explains the rest. Targets without a `gen/` folder build without hardware
encoding or H265 decoding.

Each has a `README.selixyyap.md` with its changes.

Crates that aren't vendored are in
`~/.cargo/registry/src/index.crates.io-*/NAME-VERSION/`. libwebrtc's headers are in
`$LK_CUSTOM_WEBRTC/include` inside the development shell.

### Media libraries

Three libraries decode and encode media, each for its own formats. The C
files named here are in `crates/common/media/native/`.

- LiveKit's libwebrtc archive, `$LK_CUSTOM_WEBRTC` in the development shell,
  holds libvpx, dav1d, libyuv and Chromium's FFmpeg, which has H264 and
  common audio codecs but no HEVC decoder. `decode.c` decodes watched VP8
  and H264 streams with it, and `av1.c` watched AV1 with its dav1d.
  `video.c` plays video files: libavformat demuxes, libavcodec decodes
  H264 and the sound, libvpx VP8 and VP9, dav1d AV1, and libyuv converts to
  RGBA. It also decodes the soundboard's MP3
  and Ogg sounds, which have no pictures. `vp8.c` and `clip.c` encode VP8 and VP9
  with libvpx, `picture.c` scales with libyuv, and `camera.cc` captures
  through libwebrtc's capture module.
- `vendor/ffmpeg-src` holds only the GPU encoders, which `hwenc.c` drives,
  and the HEVC decoder for watched H265 streams, in `hevc.c`.
- `vendor/x264-src` encodes H264 on the CPU, in `h264.c`, for Go Live and
  the camera.

Playing a file never touches `vendor/ffmpeg-src`, so what plays is what
libwebrtc's FFmpeg was built with. Check a symbol in the archive:

```sh
nm $LK_CUSTOM_WEBRTC/lib/libwebrtc.a | grep ' T avformat_open_input'
```

On NixOS, a binary run outside `nix develop` opens NVENC only with
`LD_LIBRARY_PATH=/run/opengl-driver/lib`, which the dev shell and the Nix
package's wrapper add. SelixyYap names the libva driver for each render node
itself, but `vainfo` or FFmpeg's command line on a host that sets
`LIBVA_DRIVER_NAME=nvidia` needs `env -u LIBVA_DRIVER_NAME` to reach AMD's
or Intel's driver.

## Checks

`scripts/check` enters the development shell itself when Nix is installed, and
uses the tools already installed otherwise. `scripts/check --fast`
builds with the `fast` profile, as local work does. It runs, in order:
formatting; `scripts/check-doc-links`, which fails on a Markdown link to a
missing file or heading; Clippy with warnings denied and the tests for the
whole workspace; a build; and the smoke test, which runs
`target/<profile>/selixyyap` from that build. These build the default features,
the release's: the window with Discord (see [Networks](#networks)).

Clippy checks more than its defaults: the root `Cargo.toml`'s
`[workspace.lints]` adds lints against clones, copies and collections the
code doesn't need, against leftovers such as `dbg!` and `todo!`, and asks a
reason on every `#[allow]` and a `// SAFETY:` comment on every `unsafe`
block. Each crate takes them with `[lints] workspace = true`. An allow that
only one build needs, such as dead code outside Windows or a `&mut` only
Discord uses, goes in `#[cfg_attr(<that build>, allow(...))]`.

Each step prints `=== step` and `rc=N` when it ends, with Rust's errors when it
fails, and keeps its full log under `target/check/`. The script runs every
step and exits non-zero if any failed.

A new worktree starts with an empty `target/`, and its first check compiles
every dependency. `scripts/warm-worktree`, run inside it
before the first build, copies the main checkout's `target/fast/` and
`target/check-combinations/` as reflinks, which share disk space with the
originals, and cleans the crates whose sources are in the repository, so those
build from the worktree's own files. The first check then takes about 3.5
minutes. Reflinks need a filesystem such as btrfs.

After a change under `vendor/ffmpeg-src` or `vendor/x264-src`, each check
step compiles it again; Clippy alone takes about 4 minutes. Run Clippy on the
changed crate first, `cargo clippy --profile fast -p <crate> --all-targets --
-D warnings`, to catch lints in seconds before `scripts/check`.

`git config core.hooksPath .githooks` turns on the pre-commit hook, which
checks formatting only, so commits stay quick.

Tests open no sound device. The core's tests, and the clients' once they
make their window's state, play to and record from silent stand-ins that
take and give samples at a device's pace (`audio_io::silence_audio`), so a
test is never heard and never hears the room. The ignored device tests use
the system's devices when `SELIXYYAP_TEST_AUDIO` is set; set it only with
`PULSE_SERVER` naming a private PulseAudio of null sinks, as
`scripts/run-framework-isolated --audio` makes, never the desktop's own.

## Seeing the app

`scripts/ui-session` runs SelixyYap on a private Weston display, for screenshots and
checks by hand, without touching the desktop or a real account:

```sh
scripts/ui-session start      # the preview
scripts/ui-session do 'click 40 100' 'type hello' 'key enter' 'shot sent'
scripts/ui-session relaunch   # rebuild and restart SelixyYap on the same display
scripts/ui-session stop
```

`start` builds the default build, the release's, into `target/fast/selixyyap`
and runs a copy of it on the preview. Screenshots go to `.local/ui-session/shots/`, and `scripts/ui-session
--help` lists every option and command. `start --tray` adds a stand-in tray on
the session's bus; see [the tray](tray.md#testing).

For demo footage, the session records its display at 60 frames a second:

```sh
scripts/ui-session start --size 1920x1080 --zoom 1.2 --cursor 32
scripts/ui-session do 'record start tour' 'glide 400 600' 'click 170 264 glide' \
  'glide 1000 500' 'scroll -1200 1.5' 'sleep 1' 'record stop'
```

`testing/record_host.rs` takes the frames through Weston's capture protocol
and ffmpeg encodes them to `.local/ui-session/videos/tour.mp4`, which later
starts keep. `--zoom` opens SelixyYap at that zoom level, `--cursor` shows the
pointer, `glide` and `click … glide` move it as a hand would, `scroll
PIXELS SECONDS` scrolls smoothly as a touchpad whose fingers stay down,
`fling PIXELS SECONDS` as one at a steady speed whose fingers then lift,
and `wheel NOTCHES SECONDS` turns a mouse wheel notch by notch. Weston's headless display repaints about
58.5 times a second at most, so about one frame in 40 repeats the one
before.

To see how smoothly a list moves, `start --refresh HZ` gives the display
another refresh rate, and `steps` records every repaint's row sums instead
of a video:

```sh
scripts/ui-session start --size 1920x1080 --refresh 180 --bin target/fast/selixyyap
scripts/ui-session do 'move 900 500' 'steps start notch 400 1300' 'wheel -1' 'sleep 1' 'steps stop'
testing/frame_steps.py .local/ui-session/videos/notch.rows --from 60 --to 1000
```

`testing/frame_steps.py` matches each repaint's rows against the one
before and prints how far the list moved on each repaint, the time between
repaints and between moves, the repaints that showed no move while it
moved, and how even the steps were. Weston's headless output times its
repaints in whole milliseconds and waits at least one more, so a busy
display repaints every `floor(1000 / HZ) + 1` ms or a little over: 180
gives about 164 repaints a second, 250 about 196. 

## Networks

Discord is the Cargo feature `discord`; the window shows it in every build. The
default build is the release's, the window with Discord and the messengers'
sidecar support (`bridges`).

Releases are the Discord-only build: `nix/package.nix` (`buildFeatures`) and
`scripts/package-linux.py` (`FEATURES`) name its feature, `discord`,
rather than rely on the defaults. Measure with the release's features.

A Discord-only build signs in by linking Discord by QR code, and connects with
the account linked on the device from then on. Voice calls
still need LiveKit's libwebrtc, which provides the audio processing and the
device list. A build without `desktop`, such as
`--no-default-features --features discord`, has no window: it runs only
the commands that need none.

[Network memory](measurements/README.md) compares the three builds.

With [direnv](https://direnv.net/), the repository's `.envrc` loads the Nix
development shell when you enter the folder, so commands need no
`nix develop` prefix. On NixOS, `programs.direnv.enable = true;` installs direnv
with nix-direnv, which caches the shell.

## Windows

The Linux cross-build and portable ZIP route is documented in the
[Windows beta guide](windows-beta.md). It supplies the matching Windows WebRTC
archive through the Windows Nix shell. The executable uses static CRT linkage
to match LiveKit.
`scripts/build-windows [discord] [options]` builds the Discord-only release,
the default, and passes the options to
`scripts/package-windows.py`, such as `--no-installer`.
`scripts/package-windows.py`, which `scripts/build-windows` runs, makes the
flavour's portable ZIP and compiles the installer, `packaging/windows/selixyyap.iss`, with
Inno Setup 7.1.0 under Wine. The first run downloads Inno Setup's installer,
pinned by SHA-256, and installs it into its own Wine prefix in
`.local/windows/inno-setup`, under `xvfb-run`, since it opens windows even
when silent. `--no-installer` makes only the ZIP.

Binaries people download name no folder of the machine that built them.
Rust embeds source paths for panic messages, and C's `__FILE__` reaches
AWS-LC's errors and asserts, so a plain build names its builder's home folder
thousands of times, through `~/.cargo`. `scripts/release-env TARGET`, sourced
before `cargo build --target TARGET`, maps the home folder, Cargo's folder and
the repository to `/home`, `/cargo` and `/selixyyap` with `--remap-path-prefix`
and Clang's `-ffile-prefix-map`. On Windows it takes `cargo xwin env`'s
environment and adds the C flags to it, since `cargo xwin build` sets the
`CFLAGS_<target>` the `cc` crate reads first; `scripts/build-windows` uses it.
It also gives bindgen the real target: thorvg-sys's build script passes
`--target=x86_64-none-elf` on every cross build, which can't read the MSVC
headers.
`scripts/package-windows.py` refuses an executable holding the home folder's
path in UTF-8 or UTF-16. A Linux build from the dev shell needs the same, and
its linker also writes a RUNPATH of `$PWD/outputs/out/lib` and Nix store
folders into the binary; the [AppImage](packaging.md#linux-appimage) avoids both by
building in the Nix sandbox.

The supported and packaged build route remains the Linux MSVC cross-build.
A native Windows build is for development only: it names this machine's folders
and must not be shipped. It needs Rust 1.97.1, Visual Studio C++ tools and the
Windows 10/11 SDK, LLVM with `clang-cl`, `llvm-rc` and `libclang` on `PATH`
(the SDK's `rc.exe` can replace `llvm-rc`), and NASM on `PATH`. bindgen, which
`thorvg-sys` runs, finds `libclang` only through `LIBCLANG_PATH`, `llvm-config
--prefix` or `LIBRARY_PATH`, never `PATH`, so set `LIBCLANG_PATH` to LLVM's
`bin` where `llvm-config` is not on `PATH`. A network connection is needed
once for the libwebrtc archive.
`vendor/ffmpeg-src/build.rs` and `crates/common/media/build.rs` select
`clang-cl` for MSVC targets only when `CC`/`CXX` are unset, because FFmpeg's x86
assembly and the camera shim's Clang warning flags need it; an explicitly
selected compiler wins.

```powershell
cargo build --release
```

The downloadable package needs none of these tools to run.

Before accepting the Windows build, check text entry, selection, copy/paste,
keyboard focus, navigation, both renderers, resizing, normal close, and reopen
on the tester's actual GPU.

## Logs

SelixyYap logs only its own operational events at info level and above. Dependency
logs are disabled on purpose, because they can expose authentication data or
message content. SelixyYap ignores `RUST_LOG`; `SELIXYYAP_LOG=debug` turns on SelixyYap's own
debug logs (`crates/common/playback/src/logging.rs`).
Typed text never enters the log. Future errors must use fixed event
names and safe classifications rather than raw protocol responses or SDK Debug
output.

## Initial resource measurement

After a `measure` build with the release's features (see
[Networks](#networks)), open `target/measure/selixyyap` inside the Nix shell;
measure `release` only for the shipped build's absolute numbers. Leave it
inactive for at least 15 seconds, then sample its PID on Linux.
`scripts/ui-session` writes the PID of the SelixyYap it runs to
`.local/ui-session/selixyyap.pid`.

```sh
scripts/measure-process PID --seconds 30
```

The JSON reports mean and peak RSS, mean PSS, CPU use relative to one core,
and GPU engine counters when the driver exposes them through `/proc/PID/fdinfo`.
An unavailable GPU metric is reported explicitly. Record hardware, account and
room counts, renderer, build mode, warm-up, window size and activity alongside
the output.
