# Discord in SelixyYap

| Area | Works on Linux | Open |
| --- | --- | --- |
| [Linking](#account-linking) | QR code from Settings, or the sign-in page; email or phone and password, second factor; up to five accounts, switched from the account card; unlinking; Discord's captcha, in the browser | Verify the reported two-captcha ticket rejection against real Discord |
| [Voice](voice.md) | Server voice channels, [a card of who is in one](voice.md#who-is-in-a-voice-channel), [how long each one's call has gone on](voice.md#how-long-a-channels-call-has-gone-on), mute, deafen, per-person volume, [moving people to another channel](servers.md#someones-menu-in-a-voice-channel) from their menu or [by dragging them](servers.md#dragging-someone-to-another-voice-channel), voice gate with its sensitivity, [push-to-talk](voice.md#push-to-talk) and [keybinds](../keybinds.md) for mute, deafen and the input mode, [DeepFilterNet noise suppression](voice.md#microphone) and its strength, taking a room's echo out, [camera video](voice.md#camera-video), [the soundboard](voice.md#soundboard) | A check of Windows audio, cameras and keybinds on real Windows, and of keybinds on real Wayland desktops |
| [DM calls](voice.md#dm-calls) | Starting, ringing, answering and declining DM and group DM calls, with cameras | A check by hand through real Discord |
| [Go Live](go-live.md) | Sharing a screen with its sound, watching streams | A check on real Windows |
| [Channels and messages](messages.md) | History, live updates, sending, replies, edits, reactions, files, embeds, custom emoji, stickers, spoilers, unread state and [marking a message unread](messages.md#mark-unread-and-message-links), notifications and their settings, member lists, pinning messages, pins and search, a channel's topic and header, server, category and [channel menus](servers.md#a-channels-menu), [forwarding](messages.md#forwarding), pinning channels to the top, [following channels](servers.md#following-channels), invites, [joining by invite](servers.md#joining-by-invite), [scheduled events from their links](servers.md#event-links), Discord's own channel, message and profile links, making and changing channels, [server settings](server-settings.md)' Server Profile, Engagement, Boost Perks, [Emoji](server-settings.md#emoji), [Stickers](server-settings.md#stickers), [Members](server-settings.md#members), [Roles](server-settings.md#roles), [Invites](server-settings.md#invites), [Safety Setup](server-settings.md#safety-setup), [Audit Log](server-settings.md#audit-log), [Bans](server-settings.md#bans), [Server Template](server-settings.md#server-template) and [Delete Server](server-settings.md#delete-server-and-transfer-ownership), [channel settings](server-settings.md#channel-settings) and their permissions, [two-factor authentication](server-settings.md#two-factor-authentication), threads, a channel's list of them and starting them, [forums](servers.md#forums), leaving servers, [bots' buttons, dropdown menus and forms](messages.md#bots-buttons-menus-and-forms), their radio groups, checkboxes and file uploads included, [apps' slash commands](messages.md#apps-commands), [context-menu commands](messages.md#apps) and [who used one](messages.md#who-used-an-apps-command) | The rest of a server's settings and its privacy, membership forms when joining |
| [DMs](people.md#dms) | DMs, group DMs, message requests and spam, starting a DM, [a DM's menu](people.md#a-dms-menu): pinning, muting, closing and leaving a group | |
| [Friends](people.md#friends-and-requests) and [profiles](people.md#profiles) | Friends list, friend requests, adding by username, profile cards with their badges, others' server tags and their servers' cards, the DM panel, custom status, [editing one's profile](people.md#editing-ones-main-profile), with its theme, name style and server tag, and [server profiles](people.md#editing-ones-server-profile), notes, friend nicknames, removing friends, ignoring, blocking and unblocking, also [from a profile](people.md#profiles), [the blocked and ignored lists](people.md#friends-and-requests) and [who may message or friend the account](people.md#privacy-settings) | Changing the username |

Each area has a doc of its own: [voice](voice.md) and calls, [Go
Live](go-live.md), [channels and messages](messages.md), [servers](servers.md)
with their menus, invites, channels, threads and forums, [server
settings](server-settings.md) with channel settings and two-factor
authentication, and [DMs, friends and profiles](people.md) with presence, game
detection and Spotify. The [later list](#later) has what's left to do, and
[adding a feature](adding-a-feature.md) walks a new one through each layer.
[When Discord refuses the saved login](signed-out.md) covers signing out on
a 4004 close and the sign-in page's saved accounts.

SelixyYap connects to Discord directly, so a person who links their Discord account
doesn't need the Discord desktop app. SelixyYap joins Discord voice as that person,
shows their servers, channels and DMs, and sends and receives messages. SelixyYap must still be complete without Discord: nothing
Discord-related appears until someone links an account, and Discord work doesn't
replace beta features of SelixyYap itself.

Protocol references: Discord doesn't document what its own client sends. The
community's
[discord-userdoccers](https://github.com/discord-userdoccers/discord-userdoccers)
does, for example in `pages/gateway/gateway-events.mdx`,
`pages/topics/read-state.mdx`, `pages/resources/relationships.mdx`,
`pages/remote-authentication/desktop.mdx` and `pages/topics/cloud-uploads.mdx`.
The settings protobuf is in
[discord-protos](https://github.com/discord-userdoccers/discord-protos).

## Risk to accounts

Discord's terms don't allow third-party clients to use personal accounts.
Bans are uncommon, but they happen, and Discord can change its protocol and
break SelixyYap at any time. Linking is opt-in per person. SelixyYap shows this warning
before linking, and each person decides for their own account.

Behave like the official client to keep the risk low. Respect rate limits,
never act without a user action behind it, and don't poll. Keep all Discord code
in one crate, so a protocol change breaks only that part and SelixyYap can disable it
without affecting the rest of SelixyYap.

### Staying within Discord's limits

SelixyYap follows the rules Discord documents for every client:

- **HTTP rate limits.** Each request's route maps to the bucket Discord names in
  `X-RateLimit-Bucket`. Discord counts a bucket apart for each major ID, the
  channel, server or webhook, so SelixyYap keys its count by both: sending in one
  channel doesn't hold back another. SelixyYap waits for an empty bucket to reset
  before it asks again. It also waits after a global 429, marked so in the
  headers or the body. If Discord still answers 429, SelixyYap waits the body's
  `retry_after`, or `Retry-After`, or a second when Discord names neither, and
  tries once more. A wait longer than a minute fails at once, with a message to
  try again later.
- **Invalid requests.** Discord bans an IP that sends 10,000 requests in a
  10-minute window answered 401, 403 or 429. SelixyYap doesn't ask for what it knows
  will be refused: a channel the account's roles hide shows a notice instead
  of fetching messages.
- **Gateway resume.** When the connection drops, SelixyYap resumes the session at
  READY's `resume_gateway_url` with op 6 and the last sequence number, and
  Discord replays what was missed. SelixyYap also resumes after op 7, after op 9
  with `d: true`, and when a heartbeat goes unacknowledged. It identifies again
  only when Discord won't resume: op 9 with `d: false`, close codes 4007 and
  4009, or three failed attempts. After op 9 it waits a random one to five
  seconds first, or longer when sessions keep ending. Opening a connection,
  Discord's HELLO and each send give up after 10 seconds, and the READY that
  answers IDENTIFY after 60 seconds, so a dead connection fails and reconnects
  rather than hangs on « Connecting to Discord ». SelixyYap drops a connection without a close frame,
  because a close with 1000 or 1001 ends the session.
  While it resumes, the snapshot's status is `Connecting` (the gateway sends
  the session its own `RESUMING` before the first attempt, `RESUMED` ends it);
  between two sessions it is `Reconnecting`. Both show the connecting screen
  ([window](../client/window.md#the-connecting-screen)).
- **Gateway send limit.** A connection may send 120 commands a minute and is
  closed with 4008 past that. SelixyYap holds commands back at 110, so heartbeats
  always fit. The connection runs in a task of its own, so heartbeats go on
  time while commands wait.
- **Backoff.** Reconnects back off from 2 to 60 seconds, and start over only
  once a session has stayed up for a minute. Each wait is a random 50% to 100%
  of the step, so clients cut off together don't return together. Reconnect,
  on the account card while offline, ends the wait and connects at once. SelixyYap sends
  at most 10 IDENTIFYs an hour: an account that keeps identifying gets flagged,
  so past that SelixyYap stops reconnecting and says so until it restarts. The first
  heartbeat comes after a random part of the interval, as Discord asks.
- **Typing.** Mention search waits 300 ms after the last key before it asks
  Discord for members, so typing a name sends one search, not one per letter.
- **Cookies.** SelixyYap keeps the cookies Discord's servers set and sends them
  back where they apply, as any HTTP client with a cookie jar does. These are
  Discord's device cookies and Cloudflare's rate limiting and bot management
  cookies. One jar serves the whole process. Persistent cookies are saved,
  readable only by the user, in `discord-cookies.json` in the data directory,
  so SelixyYap stays the same device across restarts. SelixyYap can't pass a Cloudflare
  challenge or captcha, so it never has a `cf_clearance` cookie.
- **Headers.** Every API request carries what the web client's carry:
  `X-Super-Properties`, the same description of the client as the gateway's
  identify, `X-Discord-Locale` and `Accept-Language` for English, and
  `X-Discord-Timezone` with this machine's time zone. `X-Debug-Options`
  stays off, as it does in the web client until a debug option is on.
- **Downloads.** Pictures and files from Discord's CDN download sixteen at a
  time, over one HTTP/2 connection, as a browser's requests to one host go.
  Avatars, server icons, banners, emoji and stickers have sixteen turns of
  their own, apart from previews and files, so neither waits behind the
  other. Their newest batch goes first, in its order: rows on screen now
  come before rows scrolled past, and opening the emoji picker queues its
  pictures in the picker's order instead of asking for hundreds at once.
  A start fetches the sticker picker's pictures ahead into the disk cache,
  which decodes none of them and holds none. Avatars, server and channel icons
  and banners are asked for as WebP, as the web client does: a tenth of
  the PNG's weight.
  One kept on disk shows without waiting for a turn. A file someone asked
  for, such as the image the viewer shows or one they save or copy, skips
  the queue. A
  download that gets nothing from Discord for 20 seconds gives up, so a
  connection lost to a network change or sleep doesn't hold the queue; while
  requests wait, an HTTP/2 ping that goes unanswered closes that connection.

## Account linking

The sign-in page copies Discord's web login page: an email or phone and a
password on the left, a QR code on the right, which SelixyYap asks Discord's
remote login service for as soon as the page shows, as the web page does, and
which the person scans with the Discord phone app. Pasting a token isn't
offered. Linking also runs from Settings, under Discord.

HTTPS requests and WebSockets alike trust the certificates the system trusts,
through `rustls-platform-verifier`, so a reverse proxy whose CA is in the
system's store works. The WebSockets share one TLS setup,
`selixyyap_discord::websocket`.

The remote login gateway (`wss://remote-auth-gateway.discord.gg/?v=2`, with
Discord's web origin) works as Discord's own login page does,
`selixyyap_discord::remote_auth`:

1. SelixyYap makes a 2048-bit RSA key and sends its public half, as base64 DER.
2. Discord sends a nonce encrypted to it (RSA-OAEP with SHA-256), and SelixyYap
   answers with the SHA-256 of the nonce, base64url, which proves it holds the
   key.
3. Discord sends a fingerprint, and the code carries
   `https://discord.com/ra/{fingerprint}`.
4. Scanning it sends who scanned (`id:discriminator:avatar:username`, encrypted
   to the key), and SelixyYap shows "Confirm on your phone".
5. Confirming sends a ticket, which `POST /users/@me/remote-auth/login` trades
   for the login, encrypted to the key again.

The gateway closes the connection when the QR session times out, and SelixyYap
connects again for a new code while the code is on screen. Saying no on
the phone stops linking, with "Try again". The key lives only in memory for the
one attempt. The `rsa` crate carries the Marvin timing advisory
(RUSTSEC-2023-0071), which needs an attacker to time many decryptions; SelixyYap
decrypts three messages from Discord per attempt. Linking connects Discord at
once, without restarting: voice reaches it through a slot the chat backend
fills. When Discord can't start then, or as SelixyYap starts, such as when the
credential store can't be read, SelixyYap says why. What waits on Discord, such as
a friend request, the custom status or a profile, fails with that reason
rather than waiting, as it does when the chat backend stops.

Discord may ask for a captcha when trading the ticket, as it does of logins
from devices it doesn't know ([captcha
handling](https://docs.discord.food/topics/captcha-handling)): a 400 with
`captcha_key`, an hCaptcha site key that changes, and often `captcha_rqdata`,
`captcha_rqtoken` and `captcha_session_id`. SelixyYap has no web view, so
`captcha.rs` serves a page with the challenge on `127.0.0.1`, at a random path,
and opens it in the browser; the dialog says so and can open it again. The page
loads hCaptcha's `api.js` with `host=discord.com`, as hCaptcha's mobile SDKs
name the host they stand for, sets the rqdata, and posts the solution back.
SelixyYap trades the ticket again with `X-Captcha-Key`, `X-Captcha-Rqtoken` and
`X-Captcha-Session-Id`. While a challenge is open, SelixyYap sends heartbeats if
the gateway is still connected. It shows up to three challenges per attempt. The
listener lives only while the page waits, so nothing stays loaded afterwards.
It serves browser requests independently so an idle connection can't delay the
challenge. If Discord rejects the ticket with code 20042, SelixyYap asks you to
start again with a new QR code. [Joining by invite](servers.md#joining-by-invite)
shows Discord's captchas the same way.

Signing in with an email or phone and a password goes through
`selixyyap_discord::sign_in`, driven by `selixyyap_core::discord_sign_in` beside
the QR code, which stays on screen meanwhile:
`POST /auth/login` (`login`, `password`, `undelete`, `login_source`,
`gift_code_sku_id`) answers with a token, a second-factor ticket naming the
account's methods, an hCaptcha, a new location to confirm from the email
(`ACCOUNT_LOGIN_VERIFICATION_EMAIL`), a disabled account (20013) or one
scheduled for deletion (20011, sent again with `undelete`), or errors under
each field. The ticket goes to `POST /auth/mfa/totp`, `/auth/mfa/sms` (after
`/auth/mfa/sms/send`) or `/auth/mfa/backup`. Security keys need a browser and
aren't done; "Forgot your password?" and the passkey link open Discord's login
page in the browser. A field left empty is refused before anything is sent.
Discord's errors show under their field, the new-location message under the
login field as on the web, and a captcha opens in the browser as for the QR
code. The page never logs or keeps the password: `SignIn` has no `Debug`.

Several accounts can be kept, five at most as in Discord
(`selixyyap_discord::accounts`): each login has its credential entry,
`discord-token:<id>`, the id read from the token's first part, and the list
(name, avatar, active account) is kept as JSON under `discord-accounts`. The
single entry of earlier versions moves to its account the first time it is
read; it is removed only once the new entry reads back. That account keeps the
data folder it had; the others get `accounts/<id>/` in it, chosen as SelixyYap
starts. Signing out removes only the active account; another saved one takes
over. "Switch Accounts" on the account card lists them, as Discord's submenu
does, and switches without restarting: the backend ends the Discord session
without signing out, makes the other account active, moves Discord's files to
its folder (a session still saving keeps the folder it started with) and
connects it. "Manage Accounts" opens Discord's "Manage Accounts" window: log
in to another account, log one out from the menu of its "…" button (its own
`POST /auth/logout`), or add one,
which shows the sign-in page over the window while the active account stays
connected; the new login becomes the active account.

The Discord tokens live in the OS credential store, with no file fallback, and so
does the key of what SelixyYap keeps to show while it connects: the account,
recent messages, profiles, favourite GIFs and the previews of attachments and
links, each file encrypted with XChaCha20-Poly1305
(`crates/selixyyap-discord/src/cache/sealed.rs`). The names of the messages' and
profiles' files carry channel and user ids. Avatars, emoji and other pictures
public on Discord's CDN are kept plain, as is the video playing, deleted once it
stops. Unlinking deletes the files and the key.

The token gives full control of the account. A device that links appears in
Discord as its own session.

Unlinking a device, from Settings or by signing out,
leaves any Discord call, ends the session with `POST /auth/logout`, and deletes
its token.

## Later

In rough order. The browser covers these until then.

- Sorting and filtering a forum's posts by tag, and the gallery layout of
  forums and media channels.
- Naming, colouring and deleting a server folder from its menu; dragging
  servers makes, fills and empties folders already.
- A server's membership form and onboarding questions when joining by
  invite, and invite cards in messages.
- A server's privacy settings: direct messages, message requests and
  activity status from its members.
- Discord's voice settings beyond those above, and push-to-talk's sounds,
  key combinations as its key, and more than one key.
- A server's soundboard sounds in its settings.
- Activities, and the rest of a server's settings.
- The blocked on the friends page, beside Online and All.
- Animated custom emoji, which show their first frame.
- Copying custom emoji: copied text has their private code points, not
  `:name:`.
- A custom status's end while SelixyYap is closed, or set from a device whose
  clock is off: SelixyYap trusts the time Discord gives.
- Opening embed pictures from a card in the viewer with their neighbours.
- A smaller READY. SelixyYap identifies with an empty
  `client_state.guild_versions`, so every connect brings every server in full.
  Discord's web client, when it has a local cache, sends each server's
  version from its last READY, with `highest_last_message_id`,
  `read_state_version`, `user_guild_settings_version`,
  `user_settings_version`, `private_channels_version` and `api_code_version`,
  and Discord leaves out what hasn't changed. SelixyYap would keep those versions
  beside its saved snapshot, fill in what READY leaves out from it, and
  Discord answers the same way.

## Memory

The Discord connection and its server state count towards the same targets as
the rest of SelixyYap: under 250 MiB settled idle and under 400 MiB in a ten-person
call. Large servers carry big member lists, so request members only for the
channel on screen. Measure settled idle and a Discord call with the method in
[measurements](../measurements/README.md).

## Testing

Il n'y a pas de faux serveur Discord pour l'instant : les tests qui en avaient besoin
ont été retirés, et un autre sera écrit. Ce qu'un faux serveur ne peut pas montrer,
comme les médias et DAVE avec les serveurs de Discord, demande un vrai Discord. Utiliser
un compte de test séparé, que le propriétaire fournit, sur un serveur de test privé.
Lancer ces tests à la main, jamais en CI : des connexions automatisées répétées font
signaler les comptes. Garder le jeton de test lié par QR dans le trousseau du poste de
développement, comme tout accès Discord.

## Licences

davey is permissive, so closed-source SelixyYap can use it. GPL clients
such as [Abaddon](https://github.com/uowuo/abaddon) are reference
material only.
