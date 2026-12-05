# `lib.rs`

Shared client behavior. UI adapters dispatch actions and render the resulting state.

## `MENTION_SUGGESTIONS`

How many people the composer suggests for an `@` word, and how many roles
and groups after them.

## `DEFAULT_REACTIONS`

Reactions offered before someone has used any, in order.

## `NewDm`

The dialog for starting a DM, while it's open.

## `NewDm::discord`

Who each network found for the query.

## `NewDm::starting`

A DM is starting.

## `DiscordLink`

Linking a Discord account by QR code or token, while it's under way.

## `DiscordLink::Starting`

SelixyYap is asking Discord for a code.

## `DiscordLink::Checking`

Discord is checking a pasted token.

## `DiscordLink::Code`

The code to scan, as the address it carries.

## `DiscordLink::Scanned`

Someone scanned it, by their username, and confirms on their phone.

## `DiscordLink::Captcha`

They confirmed, and Discord wants a captcha solved first, on the page
at this address, open in the browser.

## `AddFriend`

The dialog that sends a friend request by Discord username.

## `AddFriend::outcome`

The last request's outcome: who it went to, or why it didn't.

## `PersonDialog`

A dialog from a Discord DM's or member's menu about its person: writing
a note or a friend nickname, confirming an unfriending or a block, or in
a server, their nickname, a timeout, a kick or a ban.

## `PersonDialog::name`

Their name, as the DM or the server shows it.

## `PersonDialog::location`

Where in Discord's client it was asked from, which unfriending and
blocking tell Discord, such as "ContextMenu".

## `PersonDialog::text`

The note, nickname or reason as it stands; `None` while the note is
on its way.

## `PersonDialog::server`

The Discord server, by its server id, for a member's dialog.

## `PersonDialog::choice`

Which of a timeout's [`TIMEOUT_TIMES`], or of a ban's
[`BAN_HISTORY`], is chosen.

## `PersonAsk`

What a [`PersonDialog`] asks for.

## `PersonAsk::Call`

Whether to start a call with them, unless told not to ask again.

## `PersonAsk::Nickname`

The nickname this account gives a friend.

## `PersonAsk::ServerNickname`

Their nickname in the server, this account's own included.

## `StatusEditor`

The dialog that sets the Discord custom status.

## `ClearAfter`

When a custom status clears itself.

## `ClearAfter::Today`

At the next local midnight.

## `ClearAfter::at`

Unix milliseconds when it clears, from `now`.

## `NewDm::people`

Everyone found, Discord's first.

## `Pins`

A DM's pinned messages, while their list is open.

## `Pins::messages`

The latest pinned first; `None` while they're on their way.

## `Search`

A search, while its results show: of a DM, or of a whole Discord server,
which stays open while its channels do.

## `Search::place`

Where it looks: a DM's room id, or a Discord server's id.

## `Search::total`

How many messages it found in all, of which `results` are loaded,
the newest first.

## `Search::next`

Where the next page of results starts among them all.

## `Search::loading`

A page of results is on its way.

## `Search::more`

Found messages are still to load.

## `AddPeople`

Adding friends to a DM, while the picker is open: to a one-to-one DM
it makes a new group, with the other person too.

## `AddPeople::chosen`

The friends chosen, by user id, in the order chosen.

## `GROUP_LIMIT`

The most people in a Discord group DM, this account included.

## `FORWARD_LIMIT`

The most conversations a message is forwarded to at once, as Discord's
client allows.

## `Forwarding`

A message being forwarded, while its dialog is open.

## `Forwarding::room`

The room the message is in, and its item there.

## `Forwarding::quote`

What the dialog shows of it: its text, or its first file's name.

## `Forwarding::chosen`

The conversations chosen, in the order chosen, up to
[`FORWARD_LIMIT`].

## `Forwarding::note`

The message added to it when it was last sent, which the dialog
shows again after a failure.
