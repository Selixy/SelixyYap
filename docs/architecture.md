# Application core and client UI

SelixyYap's Cargo workspace is split in layers, so a change rebuilds only
the crates above it. The root `selixyyap` package is the executable: the
commands that need no window, then the GPUI window.
[`crates/common`](../crates/common) holds what every layer shares, one crate
per responsibility: `model` (rooms, messages, people, servers, and the
commands and events between the window and the networks), `media` (pictures,
cameras and codecs, with their native code), `playback` (videos, voice
messages, sound, Lottie stickers), `i18n` (translations, clock, keybinds),
`theme` (colours, gradients and Discord's `backdrop` formulas), `settings`
(what changing a setting does), `notify` (the names of the notification
choices, which both windows share), `server_settings` (what a server's and a
channel's settings show), `profile` (a profile's effect, frame and nameplate,
its editor's drafts, name style and status), `words` (the word
prediction plugin's process and its bubble's state), `plugins` (the plugin
contract, the catalogue and importing) and `runtime`.
[`crates/protocol`](../crates/protocol) holds one crate per messenger, which
talks to its network and speaks the model's types: `discord`, and `bridges`
for the sidecar's messengers.
[`crates/application`](../crates/application) is the application's logic:
its state, what each action does and how each event changes it.
[`crates/selixyyap-core`](../crates/selixyyap-core) runs it: the networks'
loop, voice and calls, and re-exports the crates below under their old paths.
[`crates/selixyyap-discord`](../crates/selixyyap-discord) holds the Discord protocol:
login, the gateway, the HTTP API and voice.
[`crates/gpui`](../crates/gpui) is the window, written in GPUI on the same
core: `app` is its library, which `selixyyap` runs, `kit` its theme and
elements, `chat` the rendering of messages, `zones` the areas of the window
and `screens` the screens that take its place or open over it
([how it's laid out](client/structure.md)); see [the client](client/README.md).
[`crates/common/desktop`](../crates/common/desktop) holds what the system gives
the window: the tray, notifications, links, keybinds, the single instance,
updates.
[`testing/hosts`](../testing/hosts) builds the stand-ins `scripts/ui-session`
runs beside SelixyYap: a tray and a recorder of its test display.

```mermaid
flowchart LR
    UI[GPUI window] -->|Actions| App[Application model]
    App -->|State| UI
    App -->|Effects| Adapter[Client event loop]
    Adapter -->|Commands| Backend[Discord and voice backends]
    Backend -->|Events| Adapter
    Adapter -->|Apply events| App
```

## Where things live

The window is `crates/gpui`, one crate per zone or screen ([how the client is
built](client/structure.md) lists them). Its fonts and icons are in
`crates/common/assets`. The root crate's `src/` holds `main.rs`, which runs a
command or the window, and `build_info.rs`; the desktop's parts are in
`crates/common/desktop`.

The Discord connection is `crates/selixyyap-discord/src/service.rs`, with its
parts in `service/`: `tracker.rs` keeps the account's servers, voice, DMs,
friends and settings current from gateway events, `publisher.rs` sends out
snapshots of it, and `member_lists.rs` keeps the member lists beside
channels. The service publishes an `Arc<Snapshot>` on a watch channel;
`crates/protocol/discord/src/discord_text.rs` receives it and passes it on as
`Event::Discord`, which `show_snapshot` in `application/discord_account.rs`
applies. `discord.rs` turns a snapshot into rooms and servers, making again
only those that changed.

The other messengers (WhatsApp, Messenger, Instagram, LinkedIn) come through a
sidecar process; see [bridges](bridges.md).

Media in `crates/selixyyap-core/src/`: `playback.rs` is the video playing in
the conversation view, which `video_player.rs` plays in the stream worker.
`stream_worker.rs` runs Go Live and video playback in a child process,
`selixyyap --stream-worker`, so their memory goes when they stop. Videos,
GIFs turned into videos and soundboard sounds that others send are decoded
in a second child, `selixyyap --decode-worker` (`playback/src/sandbox/`), with
no environment, files, network or new privileges (landlock and seccomp on
Linux), so a decoder's memory bug doesn't reach the keyring or the token. `video.rs`
reads video files, `encode.rs` encodes Go Live and the camera, and
`decode.rs` decodes a watched stream, each through C in `native/*.c`.
`audio_io.rs` and `audio_io/` are SelixyYap's own sound devices.

`vendor/` holds GPUI, patched, webrtc-sys, davey and tungstenite, plus x264's and FFmpeg's C source; see
[dependency sources](building.md#dependency-sources). LiveKit itself comes
from crates.io, not `vendor/`.

## Shared application behavior

[`application.rs`](../crates/application/src/lib.rs) owns navigation,
remembered channels, per-room drafts, replies, the message being edited, delete confirmation,
selected timelines, account and trust status, history loading, call controls and
voice-switch confirmation. The backend saves drafts in the encrypted session
store.
Its local preview uses the same model and emits no network effects.

A client sends an `Action` to `Application::dispatch` and applies backend events
with `Application::apply`. These methods return effects for starting a session
or sending a backend command. `AppState` supplies ordinary Rust data for rendering,
including shared timeline storage through `Arc<Vec<Arc<ChatMessage>>>`, whose
rows a backend sends again unchanged when they didn't change. Its rooms and
servers are `Arc`s shared with each network's own lists, which keep a room
or server while it stays the same. `dispatch`
routes each action to a method in the module for its area, under
[`application/`](../crates/selixyyap-core/src/application); the `mod` lines at
the top of `application.rs` list them. For example, `compose` holds the
composer, `aside` shows a Discord thread beside the open channel, and
`places` builds the menus of Discord servers, categories and channels.

The window ([`crates/gpui`](../crates/gpui)) owns input widgets,
password masking, focus, filtering, scroll position, list virtualization,
device selectors, window state, theme and icons. It holds the application in
its `Client` (`crates/common/client`), and after each batch of the backend's
events takes in only what changed. A programmatic composer update uses the
new room's draft, so it cannot overwrite that draft with the previous room's
text.

Timeline rows retain text, attachment dimensions and message actions for all
loaded history. The timeline ends at the newest message, or is a window of
older messages that doesn't reach it (`AppState::detached`): `Action::Jump`
to a message that isn't loaded sends `Command::Around`, and the backend
shows the messages around it in place of the timeline, answering with
`Event::HistoryLoaded` before the window's `Event::Timeline`, so the
application can leave timelines meant for what showed before.
`Command::Earlier` and `Command::Later` add a page at either end, and each
`Event::HistoryLoaded` says whether the timeline reaches the room's first
message and its newest. `Command::Present` shows the newest again: Discord
keeps them beside the window, following live events, and does not load them again. The UI reports visible item ids, with six rows of margin on
each side, through `Action::VisibleMessages` and `Command::VisibleMessages`.
Discord downloads and decodes previews for those items and release
distant decoded handles. A report goes out at once after a quiet spell and at most every 50 ms
while the view moves; reports reject old rooms,
and refresh when temporary message ids become server event ids even if the
row count stays the same. Discord's recent channels share an 8 MiB LRU cache
of decoded preview pixels; closing a channel clears its own preview handles
and the remembered application's handles. Active rows can hold additional
images outside the cache budget.

Virtualized server, DM, member, friend and message rows carry avatar URLs.
The window asks for a picture as a row that shows it is built
(`pictures.rs` in the client), and missing pictures are fetched in one batch.
selixyyap-core decodes pictures into the renderer's own format
(`set_pixel_buffers`), so the window draws a picture from the core's pixels
rather than a copy. A one-second timer releases animation decoders and their
last frames after they stop being used, and stops itself when no decoders
need checking.

## How a UI change flows through the code

A visible change usually touches each of these steps:

1. **View.** Each area of the window is a view in a crate of `crates/gpui` that
   observes the `Session` entity and draws the state (`AppState`) with the
   kit's elements. [How the client is built](client/structure.md) lists them.
2. **Input.** A press, text or key becomes an action of the area, which the
   view sends to the `Session`.
3. **Application.** The `Session` turns it into an `Action` and
   dispatches it through the `Client`, which calls `Application::dispatch` and
   executes the returned effects. `Action` and `dispatch` are in
   `crates/application/src/lib.rs`, which routes each action to the
   module for its area in `crates/application/src/`.
4. **Backend.** An `Effect::Backend(Command)` goes through `Backend::send` to
   the chat actor in `crates/selixyyap-core/src/chat.rs`, which routes it to the
   network its room id names, or to voice. Discord lives
   in `discord.rs`,
   `discord_text.rs` with its modules in `discord_text/`, `discord_voice.rs`,
   `discord_audio.rs` and `discord_link.rs`, all under
   `crates/selixyyap-core/src/`. The Discord protocol itself is in
   `crates/selixyyap-discord`, and `src/event.rs` there names the gateway's
   events. Backend events come back through `Application::apply`.
5. **State to window.** After a dispatch or a batch of events, `sync.rs`
   takes in what changed (the core counts changes to its rooms, servers and
   people lists, and shares messages by `Arc`), and the next view draws it.

SelixyYap's own sound outside LiveKit's calls goes through
[`audio_io.rs`](../crates/common/playback/src/audio_io.rs): Discord voice, the input
meter, ringing, SelixyYap's sounds, a watched stream's or a video's sound, and what
other applications play for Go Live. It opens a microphone or speakers by the
device id LiveKit lists, `None` being the system's default, and reads or writes
on the caller's thread in the caller's own buffers. On Linux that's
PulseAudio, or PipeWire's PulseAudio server; on Windows it's WASAPI in shared
mode, with WebRTC's device ids naming its endpoints.

Each `ChatRoom` carries its `network` and its `capabilities`, such as
whether its messages can be forwarded or its channels sit under
categories, which its backend sets
([`network.rs`](../crates/selixyyap-core/src/network.rs)). The application and
the UI ask a room for these rather than reading its id; code that holds
only an id reads its network with `Network::of`.

## Native backend ownership

[`backend.rs`](../crates/selixyyap-core/src/backend.rs) starts the chat actor and owns
its command sender, background task and runtime reference. The client retains
this handle for the session, independently of the selected text or voice channel.
Incoming events arrive through a Tokio receiver, so each UI framework can choose
how to wake its event loop.

The window takes that receiver's events in batches, on GPUI's own
loop. No timer polls the network or redraws an idle window. The client keeps
one backend across navigation and drops its event receiver before releasing
the backend.

Dropping the backend on
the client thread cancels its work without revoking saved credentials.

The core has no UI-framework dependency. Its native services still
depend on Tokio, SQLite, OS credential storage and libwebrtc. A browser client
will need platform implementations for those services. This split shares app
behavior without claiming the native backend already runs on the web or Android.

## Adding another native UI

1. Depend on `selixyyap-core` and render its `AppState`.
2. Dispatch user actions and execute returned effects. For a start effect, retain
   the `Backend` handle and receive its events. For a command effect, call `send`.
3. Feed rejected commands to `Application::backend_failed` and closed event streams
   to `Application::stopped`, then render the updated state.
4. Keep widget-specific work in the client. `selection_version` identifies a room
   change or re-selection; `reset_version` identifies a return to sign-in. Compare
   timeline `Arc` identities to detect timeline replacement without copying it.

Framework experiments can use the shared preview first and connect to the same
native backend afterward. They must preserve the model's behavior rather than
implement their own drafts, send handling or voice lifecycle.

## Checks and packaging

`scripts/check` checks the whole workspace, including the headless build
(`--no-default-features --features discord`); see
[building](building.md#checks). Ignored chat and voice tests belong to
`selixyyap-core`, so select them with `cargo test -p selixyyap-core`.

Library tests keep disposable fixtures under the workspace's
ignored `.local` directory even though Cargo runs them from the crate directory.
Windows runtime checks are in the [Windows guide](windows-beta.md).
