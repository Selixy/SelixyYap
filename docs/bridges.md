# Other messengers (bridges)

WhatsApp, Messenger, Instagram and LinkedIn conversations show in the DM list,
mixed with Discord's, through one program per messenger, each a plugin:
`selixyyap-whatsapp`, `selixyyap-messenger`, `selixyyap-instagram` and
`selixyyap-linkedin`, from the `selixyyap-bridges` repository (Go, which reuses
Beeper's bridge libraries). Without its plugin, a messenger doesn't run and
doesn't show; its data is kept by the plugin alone.
The `bridges` Cargo feature (on by default) builds the client side.

## Process

- `crates/protocol/bridges/src/` holds the actor. It is one more wake
  source of the chat loop (`chat::run`), beside Discord:
  `Wake::Bridge`, `Command::Bridge` and `Event::Bridge`.
- Each messenger's program starts only when its plugin is on in Settings >
  Plugins (`layout.json`), and only when the messenger is linked or being
  linked; it stops when its plugin is switched off, or with SelixyYap: its
  stdin closes, or `shutdown` is sent, and it is killed after three seconds if
  it stays. The programs share one reply queue, and their request ids come from
  one counter, so a reply finds its request. It is not polled:
  three threads sleep in blocking reads on its stdout, stderr and a write queue.
  When it dies it starts again after 1, 2, 4... 60 seconds; a run longer than a
  minute starts the waits over. It lowers its own priority (nice 10).
- Where the binary is: the path kept when the plugin was added, when it is
  still there; else `SELIXYYAP_SIDECAR` (tests, development), then beside
  SelixyYap's binary, then the `PATH`. Its name is the program's
  (`selixyyap-whatsapp`, and so on).
- Protocol: JSON lines on stdin and stdout, no network port
  (`docs/protocol.md` in `selixyyap-bridges`).
- A plugin's data is in `<data dir>/plugins/<plugin id>/` (mode 0700), and
  its messenger's sessions in `<data dir>/plugins/<plugin id>/<prefix>/`:
  `selixy-whatsapp/wa/`, `selixy-messenger/ms/`, and so on. Its `linked.json`
  names its messenger when it is linked, and `trusted.json` and
  `media_choices.json` keep its conversations; each is 0600. The program encrypts the
  sessions with a key made once and kept in the OS credential store
  (`dev.selixy.SelixyYap`, `bridges-key`), which `hello` hands over; it
  is never an argument. Unlinking deletes the messenger's folder, and the last
  one deletes the key.
- The first start after this change moves the old `<data dir>/bridges/`
  layout into the plugins' folders (`bridges/migrate.rs`), once: the sessions,
  the linked list and the trusted conversations. The media and avatar caches
  are not moved: they are copies of what the messengers hold, fetched again
  when asked, and they now live in the plugins' folders too. Contacts and the
  pins in `layout.json` still name conversations of these messengers. No message is cached on disk; the files of messages
  that were on screen are (see "Files and people").

## In the application

- `Network` has `WhatsApp`, `Messenger`, `Instagram` and `LinkedIn`; room ids
  start with `wa:`, `ms:`, `ig:`, `li:`. `Network::is_bridged` tells them from
  Discord.
- `chat.upsert` becomes a `ChatRoom` (`direct` for all, so each lists with the
  DMs); `Event::Bridge(Rooms)` carries the whole list, which
  `Application::show_lists` chains after Discord's.
- The DM list is sorted by `chat::sort_dms`: pinned first, then newest message
  (`ChatRoom::last_activity`, Unix milliseconds). Discord's DMs carry
  `Conversation::last_activity`, the order Discord uses (newest message or
  opening), so they keep their order. A room without it stays ahead.
- Pins (`AppState::pinned`) work for every DM, whatever its network, and
  reorder by dragging.
- Opening a room asks `messages.history`; live messages go straight into the
  open room's timeline, which is the only one held. Sending, editing, deleting,
  reacting, read marks and typing follow. A short page of history ends the
  scroll, except on WhatsApp: its sidecar asks the phone for an older batch and
  sends it as `history.more`, which goes before the loaded messages without a
  notification and says (`more`) whether the phone has still older ones.
  Messenger's sidecar says `history.unavailable` for an end-to-end encrypted
  conversation whose archive isn't restored (no PIN-confirmed archive device)
  when a page comes up short: the open room's history edge then shows a
  lock and "Messenger: earlier history unavailable on this device" in place
  of the start line (`AppState::history_unavailable`, `timeline::Edge`).
  New messages notify through
  `Event::Notify` as Discord's do.
- Pictures the sidecar saved are `file:` addresses, read through
  `BridgeCommand::Pictures`. Every request for pictures goes through
  `rooms::picture_effects`, which sends the `file:` addresses to the sidecar's
  actor and the rest to the Discord downloader; a messenger's avatars reach the
  rows that way. The sidecar sends `chat.upsert` again when a name or an avatar
  arrives, so a row's name and picture follow it. A row whose sidecar gave no
  name shows the address after the account.
- Settings, My Account, the "Other messengers" block under the account's card (linking is an account matter, so it has no page of its own): the risk warning, then the QR code (made in Rust
  from `login.qr`) or the field `login.ask` wants, then status and Unlink.
  Next to Unlink, "Reload conversations" forces the messenger to load its
  conversations again without linking again (`Action::BridgeResync`, then
  `BridgeCommand::Resync`, the sidecar's `resync` request). It is on while the
  messenger is Connected and off, reading "Reloading...", from the click until
  the sidecar answers (`AppState::bridge_resync`, cleared by
  `BridgeEvent::Resynced`, which also comes when the sidecar stops). What each
  messenger reloads is in the sidecar's `docs/protocol.md`; for WhatsApp it
  asks the phone for older messages of the 20 most recent conversations, one
  at a time, and they arrive as `history.more`. WhatsApp sends its whole
  history only when the account is linked, so a conversation without any
  message kept on this computer comes back only by linking again.
  A row's avatar carries its network's logo (below).

## Files and people in a conversation

- The open conversation's timeline (`bridges/timeline.rs`) keeps each
  message as the sidecar sent it and shows it with a `View`
  (`bridges/view.rs`): whether the conversation is trusted, who is who, the
  files fetched. When the view changes (a file arrives, `contact.upsert`
  names someone, the conversation's picture changes), every message is shown
  again and `Event::Timeline` goes out.
- Pictures and stickers up to 25 MB download as they show
  (`chat::Fetch::Wanted`): `Application::bridge_media_wanted` asks
  `BridgeCommand::Media` for those of the messages on screen and six either
  side, whenever the timeline or the visible range changes. The actor sends
  `media.download` once per attachment, into `<data dir>/plugins/<plugin id>/media/<hash
  of the attachment id>` (the sidecar writes it 0600 in a 0700 folder), then
  decodes it as the preview. A failed download shows "Preview unavailable" and is asked again when
  the messenger connects (`BridgeStatus::Connected`, `bridges/retry.rs`) or the
  conversation is opened again: files asked for at start-up, before WhatsApp is
  connected, fail at once, and the sidecar now waits for the connection.
  Voice messages, audio, videos and documents show as cards, with the
  small picture of the message for a video, and download when Save asks.
- A conversation is trusted, and its files download by themselves, when at
  least one holds (`bridges/trust.rs`): this account wrote in it (a `mine`
  message seen in a page of history or live; kept in
  `<data dir>/plugins/<plugin id>/trusted.json`); the sidecar says so with `Chat.trusted`
  (WhatsApp: a one-to-one conversation with someone in the address book, a
  group joined more than 7 days ago or by a contact); or the person chose it
  from the conversation's menu, "Always download media here" (kept in
  `<data dir>/plugins/<plugin id>/media_choices.json`; "Stop downloading media
  automatically" is the opposite choice and wins over the other rules). The
  Download button's "Always for this conversation" makes that same choice.
  In any other, a file is `Fetch::Locked`: its small picture
  (`Attachment.thumb`, a `data:` address for WhatsApp) shows dimmed, with the
  Download button alone (no SPOILER word) and `Action::BridgeFetch`, which
  downloads that one file. The same rule holds for the four messengers.
- Settings > Messages has "Protect against media from unknown conversations",
  on by default (`Action::ProtectMedia`): off, every visible file downloads by
  itself, whatever the conversation. The window knows which conversations are
  trusted by `BridgeEvent::MediaTrust`, for its menu.
- An author is the sender's name and picture, from `contact.upsert`
  (WhatsApp) by `Message.sender`, else the sidecar's `sender_name`, and in a
  one-to-one conversation the conversation's picture. This account's own
  messages are shown under the name of its `contact.upsert` (WhatsApp's push
  name, never the address book) or "You", never under the `sender_name` the
  sidecar stored.

## Ticks on this account's own messages

- Every own message of another messenger shows WhatsApp's ticks (`ChatMessage::receipt`)
  beside its time in the author line, and in the gutter of a grouped message
  (the time replaces them while the pointer is on it): the clock while the
  sidecar sends it (`bridges/local.rs` shows the text under an id starting
  `pending:` until the answer to `message.send` replaces it), one grey tick once
  that answer came, two grey ticks for delivered, two blue ones (#53BDEB) for
  read. Discord and the messages of others have none. The icons are the
  kit's `Tick` and `TickDouble`, drawn in SVG; the clock is the kit's `Clock`.
- The sidecar's `receipt` event carries the `sender` who received or read
  (`bridges/receipts.rs`). A one-to-one conversation counts one person; a group
  counts its other members (`Chat.members` - 1): the ticks are grey until all
  of them have the message, and blue only once all have read it, as in WhatsApp.
  The state is kept in memory by message (4096 at most), so a conversation opened
  later shows what came before; it isn't kept across a restart.

## The network's logo on a row

- On the avatar of a conversation of another messenger, the network's logo
  takes the place of the presence dot: same size, same corner, same ring cut
  into the avatar (`pictures::Mark::Logo`, which shares `Mark::Dot`'s
  `rect`). Nothing marks the name.
- Discord's DMs keep their presence dot. Settings, Appearance, Direct
  messages, "Show the messenger instead of the status" (`source_logos` in
  `layout.json`, off by default) gives them Discord's logo too. It sits in
  Appearance because it only changes how the list looks, as the profile
  switches there do.
- The logos are read at run time from `<data dir>/logos/<network>.svg` (or
  `.png`), with `discord`, `whatsapp`, `messenger`, `instagram` and
  `linkedin` as names (`Network::logo_name`). A missing or unreadable file
  shows a plain stand-in drawn by the code: a coloured disc with the
  network's initial (`logos::stand_in`).
- They are not in the repository, which may become public: they are their
  owners' trademarks. `scripts/fetch-logos [FOLDER]` downloads them from
  Simple Icons (https://simpleicons.org, npm `simple-icons`, pinned to 13.21.0,
  the last version that has LinkedIn) as monochrome SVGs filled with each
  brand's official colour. Simple Icons' icons are CC0, but the brands remain
  their owners' and are used under their brand guidelines; each person runs the
  script themselves.

## Discord's own pictures

Discord's icons and illustrations follow the same rule as the logos: none is in
the repository, `scripts/fetch-logos [FOLDER]` downloads them into
`<data dir>/logos`, and the window reads them at run time. The addresses are
those of one build of the web client, named in `scripts/discord_assets.py`
(the file list is `scripts/discord-assets.tsv`). When Discord stops serving that
build, both files are updated from a newer one.

- `connections/<type>.png`: the platforms of a profile's Connections, `<type>`
  being the account's `type`. A missing one shows a link glyph.
- `icons/<name>.svg`: takes the place of the program's own icon of that name,
  everywhere it is drawn. `trash-2` is Discord's trash can, `arrow-up-right` the
  arrow of a connection's link and `volume-2-lock` the speaker of a private voice
  channel; all are cut out of the web client's script.
- `illustrations/`: the audit log's target icons (`audit-*`), the stickers
  banner and the French flag of the language list. No screen draws them yet.

## Large groups as servers

A group of a bridged messenger with more than `network::LARGE_GROUP` (50)
participants is a server of the rail, not a DM. The sidecar sends the count as
`Chat.members`: LinkedIn and Instagram give it with the conversation, WhatsApp
with the list of joined groups, Messenger gives none, so its groups always
stay DMs. A room whose count is unknown stays a DM too. Small groups and
one-to-one conversations are unchanged.

- `bridges::translate::settle` makes such a room `direct: false`
  (`ChatRoom::is_large_group`), so it leaves the DM list and belongs to a
  server. `Application::group_servers` (`application/group_servers.rs`) makes
  one `ChatServer` per large group: its id is the room's id (`wa:...`), its one
  channel is that room, its icon is the group's picture, its name the group's.
  Opening it shows the room at once; the channel list holds that one room under
  a header named as the group. A ping (`Action::Open`) opens the server.
- The rail marks the tile with the picture of the group and, as on a DM's
  avatar, the network's logo in the corner (`rail::source_shown`, the same
  `Mark::Logo` and `logos/` files). Every server of the rail wears its
  network's logo, Discord's included, unless Appearance, "Show the source on
  servers" (`server_sources` in `layout.json`, on by default), is off.
- Unread and mentions mark the tile as a Discord server's: messages show the
  dot unless the server is "muted" (any level but All messages), mentions
  show the red count (`Chat.mentions`, below) unless the level is Nothing
  (`ChatServer::silent`).
- Notifications follow the server's level, Only @mentions until chosen
  (`group_servers::DEFAULT_LEVEL`): the usual level of a large Discord server.
  Discord's client has no fixed default to read: each server carries its own
  `default_message_notifications`, so a group, which has none, takes the level
  that suits a big crowd. `Application::group_silences` holds back a
  notification at Only @mentions unless `Notification.mention`, and at Nothing
  always; Do Not Disturb and the messenger's own mute apply first.
- The right click on the tile opens the Discord servers' menu, reduced to what
  a group has: Mark as read, Notification Settings (All messages, Only
  @mentions, Nothing) and, with Developer Mode, Copy ID. The levels are kept on
  this device (`group_notify` in `layout.json`, set through
  `Action::SetGroupLayout` and `Action::ChangeNotifications`), never sent
  anywhere.

### Communities, archives and history

A WhatsApp Community is one server of the rail: its name and picture are the
community's, its groups are its channels whatever their size, in the order
WhatsApp gives (`Chat.position`, the announcement group first when WhatsApp
ranks it so; a group with no rank comes last). The community itself is a
conversation (`Chat.community`) that no list shows as a channel or a DM. A group
carries `Chat.parent`, the id of its community (`ChatRoom::group.parent`); a
group whose community is not among the rooms stands alone, a server when large,
a DM when small (`Application::settle_places`). Everything comes from the
messenger's own data: `read_only` (only admins send, and this account is not
one) disables the composer, `announcement` marks the channel with the
announcement icon. Nothing depends on a name. A messenger's server has no
category unless the messenger has one: its channels list with no heading.

What the messenger archived (`Chat.archived`) leaves the lists for the
Archives screen (see `client/navigation.md`). It stays archived when a message
arrives, as WhatsApp's own default does ("keep chats archived"); the Archives
tile's dot and badge show what is unread or mentions this account there.
Archiving from SelixyYap (right click, Archive) on a WhatsApp conversation sends
the sidecar's `chat.archive` (`BridgeCommand::Archive`, the app state `archive`
patch of whatsmeow) and shows at once; what the phone archives or restores
arrives as `Chat.archived` and moves the conversation the same way. The other
messengers (Messenger, Instagram, LinkedIn) have no archive the sidecar sets:
their archive is kept on this device, like Discord's (`Network::syncs_archive`).

A messenger's conversation with no message the sidecar kept says "History not
available: only new messages will appear." instead of a welcome: the sidecar
cannot ask the phone for older messages without an anchor message.

### Order and folders on the rail

Discord's own order and folders live in the account's settings
(`guild_folders`) and are synchronised with every Discord client, so nothing
that is not a Discord id may ever be sent there. The groups' places stay on this
device and are merged with Discord's list when the rail is shown:

- A group's place is `GroupPlace { after, folder }`: the id of the server before
  it (empty: first) and the id of the Discord folder it sits in, kept by room
  id as `group_places` in `layout.json`.
- `group_servers::merge` puts each group after the server it follows (inside
  that folder when it names one that exists, at its start when it follows a
  server outside it). A group with no place, or whose server or folder is
  gone, comes last, in the order of the ids.
- Dragging (`rail_arrange.rs`, `server_order.rs`) works on the merged list,
  groups included, with Discord's rules. After a drop, `server_order` splits it:
  the Discord part (`discord_part`: Discord's ids only, folders left empty
  gone) is sent as `SetServerList` only if it changed, the places of all the
  groups are worked out again from their neighbours (`group_places`) and kept.
  A group may be dragged with no Discord account connected; a drop that
  changes Discord's list needs it.
- A group dropped onto a Discord server makes a folder of the two for the
  rail, and Discord is told of a folder holding that Discord server alone. Two
  groups cannot be made into a folder (Discord would not know it).
  A folder left with no Discord server in it disappears from Discord's list,
  and its groups follow their neighbour outside it.

### Mentions of this account

`Message.mentions_me` and `Chat.mentions` (unread messages that mention this
account) are the sidecar's contract (`docs/protocol.md` of `selixyyap-bridges`).
WhatsApp fills them: a message counts when its `ContextInfo.mentionedJID` holds
this account's number or LID, or when it answers one of its messages; the
history sync gives `UnreadMentionCount`. `translate::notification` sets
`Notification.mention`, `translate::room` sets `ChatRoom.mentions`. Messenger,
Instagram and LinkedIn do not give them yet: a ping there is an ordinary
message, which Only @mentions holds back.

## Blocked accounts and friend requests

The sidecar's contract (`docs/protocol.md` of `selixyyap-bridges`) has these
calls, `network` naming the messenger: `block {network, user}` and
`unblock {network, user}` (`user` is the id of a one-to-one conversation or of
a contact of the messenger), `blocklist.list {network}` answering
`[{id, name, avatar}]`, `request.list {network}` answering
`[{id, name, avatar, direction}]` (`direction` is `in` or `out`),
`request.send {network, user}`, `request.accept {network, id}` and
`request.decline {network, id}` (which also takes back a request sent). The
events `blocklist.upsert`, `blocklist.remove`, `request.upsert` and
`request.remove` carry `{network, id, name, avatar}` (and `direction`).

- `BridgeCommand::Block`, `Unblock`, `RequestSend`, `RequestAccept` and
  `RequestDecline` send them (`bridges/social.rs`). When a messenger connects,
  the actor asks for both lists (`bridges/social_replies.rs`), and the events
  keep them current; they reach the application as
  `BridgeEvent::Social(SocialEvent)` and sit in `AppState::social`
  (`crate::social`). Nothing is kept on disk: the messengers are the source.
- The status event (`account.status`) may carry `capabilities`, a list of
  `block` and `requests`. Without the field a messenger counts as able to do
  all; the lists are not asked for what it left out. An answer of `unsupported`
  to any of the calls marks the action unsupported for that messenger
  (`Social::supports`), and the window disables its button with a tooltip, or
  leaves it out of a menu; it never fails.
- The Contacts page's Pending and Blocked tabs show them with Discord's, and
  Block is in the menu of a one-to-one conversation of a messenger that
  supports it.

## The panel beside a messenger conversation

- A one-to-one conversation shows the person's card in the docked profile
  panel (the same card as a Discord DM's, `profile_body`): picture and name
  from the conversation, then what `person.info` gave: `handle` (number or
  username), `about` as the bio (WhatsApp's About, LinkedIn's headline),
  presence and `last_seen` when the messenger says. A field the messenger
  left out is not shown. The network's logo takes the dot's place on the
  picture.
- A group lists its members as a server's list does (`members.rs`):
  `chat.members` answers `[{id, name, avatar, handle, admin}]` (`admin` is
  `creator`, `admin` or absent); the list sorts the creator, then the admins,
  then the others under counted headings, names by address book, then pushed
  name, then number. Pictures come through the sidecar's avatar queue
  (`contact.upsert`). An empty list reads "No one else has joined yet."; an
  error (or a messenger that gives no participants, Messenger) reads as the
  error: the list is never left on "Loading members...".
- What each gives: WhatsApp, group info (creator, admins, numbers) and About;
  Instagram, the thread's users, admins and creator, and the username;
  LinkedIn, the participants and each one's headline; Messenger, nothing.
  Nobody gives presence without a subscription, so none is shown.

## Tests

`cargo test -p selixyyap-core --features bridges bridges`; the groups as servers: `cargo test -p selixyyap-core group_servers`. The lifecycle tests
run the real sidecar with its fake connector (`fk:`) when `SELIXYYAP_TEST_SIDECAR`
names the binary, and are skipped without it.
