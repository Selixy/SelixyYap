# `api.rs`

Discord's HTTP API, called the way the web client calls it.

## `WEB_APP`

The web client's page, which carries its build number.

## `Sending`

How a message goes, besides what it says.

## `Sending::nonce`

Matches the message to its echo from the gateway.

## `Sending::reply`

The message it replies to, in the same channel.

## `Sending::ping_reply`

Whether a reply notifies the author of what it replies to.

## `Sending::silent`

Notifies nobody, as `@silent` does.

## `NewPoll`

A poll to post, as Discord's "Create a Poll" dialog makes it.

## `NewPoll::hours`

How long it takes votes, in hours: up to 32 days'.

## `NewAnswer::emoji`

The emoji itself, or a custom one's `name:id`, as a reaction takes it.

## `NewPoll::body`

The poll as a message's `poll` field takes it. A custom emoji goes
by its id alone, as Discord's client sends it.

## `SUPPRESS_NOTIFICATIONS`

The message flag of `@silent`: no push or desktop notifications.

## `FORWARD`

The type of a message reference that forwards the message, rather than
replying to it.

## `PAGE`

The most messages one history request returns.

## `THREAD_PAGE`

How many archived threads a page of a channel's list of threads holds,
as Discord's client asks for them.

## `BANS_PAGE`

How many bans Bans fetches at a time, as Discord's client does; a
batch this full may have more after it.

## `MembersSearch`

What a members search gave: Discord's answer, or the seconds to wait
while it indexes the server.

## `AUDIT_PAGE`

How many audit log entries Audit Log fetches at a time, as Discord's
client does; a page this full may have older ones.

## `POSTS_PER_ASK`

How many posts' messages Discord's client asks a forum for at a time.

## `Span`

Which of a channel's messages a page holds.

## `Span::Latest`

The newest.

## `Span::Before`

Those before a snowflake.

## `Span::After`

Those after a snowflake, which Discord's client asks for as the
timeline scrolls down through older messages.

## `Span::Around`

Those on both sides of a snowflake, as for a jump to a message;
Discord answers even when no message has it.

## `Upload`

A file uploaded to Discord's storage, ready to attach to a message.

## `MAX_FILES`

The most files one message can carry.

## `ACK_BULK_LIMIT`

The most channels one bulk read acknowledgement carries.

## `upload_limit`

The largest file this account may send, in bytes: by its Nitro, as
[`crate::service::Account::premium_type`], or in a server boosted to
`premium_tier` 2 or 3, by the server's, whichever allows more. These are
Discord's limits since August 2026. Its client's own constant without
Nitro is still 10 MiB, but the client raises every limit to at least
20 MiB before checking a file or naming the limit.

## `Refused`

Discord answered a download with this error status.

## `Refused::rate_limited`

Whether the host asked to be asked less.

## `Refused::gone`

Whether the file isn't there any more.

## `FilePart`

Part of a file from [`Api::download_part`], its bytes as they arrive.

## `FilePart::start`

Where its bytes start in the file: 0 when the server sent the whole
file in place of the part asked for.

## `FilePart::size`

The whole file's size, when the server says.

## `content_range`

A `Content-Range` header's first byte and the file's whole size, when it
gives one: `bytes 100-199/1000` or `bytes 100-199/*`.

## `TooLarge`

A download larger than it was allowed to be.

## `Stalled`

A download that Discord stopped answering for [`STALL`], given up so it
doesn't hold its turn.

## `STALL`

How long a download may wait for Discord's next bytes. A connection lost
to a network change or sleep sends nothing more, and without a limit its
downloads would hold their turns, and every download after them would
wait, until SelixyYap closed.

## `DiscordError`

Discord's own code and words for a refusal, in its error's chain: `{:#}`
shows them, and [`code`] finds the code.

## `code`

The code Discord refused a request with, if it gave one.

## `may_work_later`

Whether a failed [`Api::download`] may work if tried later: Discord was
out of reach, failed or asked SelixyYap to slow down, rather than refusing the
file or SelixyYap refusing what came.

## `Api::token`

Empty without a login; Discord may refresh it in READY.

## `Api::base`

The API's base URL: Discord's, or the test server's.

## `Api::downloads`

Downloads going at once, so opening the emoji picker or a busy channel
spreads its pictures out rather than asking for hundreds together.
