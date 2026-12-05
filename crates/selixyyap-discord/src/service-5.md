# `service.rs` (5)

## `PendingStatus::sent`

What the last PATCH that went through carried.

## `PendingStatus::writing`

Changes made and not yet sent or refused.

## `NEW_DMS`

Discord allows starting 10 new DMs with people in 10 minutes, and treats
many more as spam; SelixyYap keeps a margin.

## `EFFECTS`

The most profile effects kept: a few cards' worth.

## `Kept`

A profile fetched lately, for a user in a server.

## `Kept::levels_asked`

Whether [`Discord::badge_levels`] asked for its badges' levels.

## `Kept::member`

Their server nickname and avatar when it was fetched: once
GUILD_MEMBER_UPDATE changes either, it's fetched again, with the
rest of what they changed in their server profile.

## `KeptServer`

A server's profile fetched lately for a server tag's card, or none for one
Discord keeps private.

## `PROFILE_AGE`

Profiles are fetched again after this long; Discord limits how often.

## `TAG_SERVER_AGE`

A server tag's card asks again after this long, as Discord's client does.

## `MISSING_ACCESS`

Discord's code for a server's profile it shows only to its members.

## `NOTES`

How many users' notes are kept before they're read afresh.

## `Frames`

Profile frames' layers by SKU, as [`Discord::kept_frame`] gives them.

## `keep_note`

Keeps a note this account has on `user`.

## `Discord::start`

Connects on the current Tokio runtime and keeps reconnecting until
Discord rejects the token.

## `Discord::live`

Message events for every channel, from now on.

## `Discord::command_index`

The apps' commands for a channel: its server's index, or the DM
with a bot's, merged with this account's own. Discord's client asks
for no other DM's or group DM's. Each index is fetched when first
asked for, which the person typing `/` or opening a menu with Apps
does, and kept until Discord's client would count it out of date
([`commands::Stale`]). A DM's that can't be had leaves the account's
own.

## `Discord::dm_bot`

The bot a one-to-one DM is with, if it's with one.

## `Discord::view`

Tells Discord a server's channel is on screen, so its messages arrive
live. With a text `channel`, its member list arrives as [`Live::Members`].
DMs arrive live anyway; with [`PRIVATE`] as the server, a group DM's
members arrive the same way.

## `Discord::mark_read`

Marks a channel read in SelixyYap, and on Discord too with `sync`.

## `Discord::mark_unread`

Marks a channel unread in SelixyYap after the message `last`, with
`mentions` of those after it calling on this account, and on Discord
too with `sync`, as Mark Unread in Discord's client does.

## `Discord::history`

A page of a channel's messages.

## `Discord::original`

The quote of the message `id` a reply answers, learning its author,
or none once it's gone.

## `Discord::learn`

Messages from a server's channel, or with [`PRIVATE`] a DM, learning
their authors. Messages fetched over HTTP carry no server profiles,
so the nicknames, server avatars and roles of authors not known yet
are asked for; they arrive as [`Live::Names`], and with `wait` the
receiver returned, if any, hears when.

## `Discord::learn_authors`

[`Self::learn`], waiting a while for the authors' server profiles,
for messages shown once rather than kept up to date.

## `Discord::reactors`

Who reacted to the message `id` with `emoji`, in the API's form: up
to `limit`, by user id, after the user `after`, named as
[`Self::people`] names them.

## `Discord::voters`

Who voted for `answer` of the poll of the message `id`, as
[`Self::reactors`] lists who reacted.

## `Discord::vote`

Votes for `answers` of a message's poll; none takes the vote back.

## `Discord::interact`

Uses a bot's message component or submits its form in this gateway
session, as the person just did. Discord takes the request at once
and tells the app's answer over the gateway, as
[`Live::InteractionSuccess`], [`Live::InteractionFailure`] or
[`Live::InteractionModal`]; this waits for it, up to
[`interactions::UNANSWERED`], and says whether it came. It is never
sent again.

## `Discord::run_command`

Runs an app's command as the person just sent it, with the contents
of its files, in the order its `files` names them, uploaded first
as Discord's client does. Like [`Self::interact`], this waits for
the app's answer; the answer's message then comes as any other,
naming the [`Live::InteractionCreated`] id in its
`interaction_metadata`.

## `Discord::submit_form`

Submits a bot's form as the person just did, with the contents of
the files its file uploads carry, in the order its `files` names
them, uploaded first. Like [`Self::interact`], this waits for the
app's answer.

## `Discord::autocomplete`

Asks an app for its choices for the option being typed: at once, or
within [`interactions::AUTOCOMPLETE_PAUSE`] of another, once typing
pauses that long, as Discord's client. Only the newest is answered:
this gives `None` for one a newer one replaced, before or after it
was sent, and for one Discord said nothing more of within
[`interactions::UNANSWERED`]. It is never sent again.

## `Discord::session`

This gateway session's id, which an interaction names.

## `Discord::end_poll`

Closes this account's poll now.

## `Discord::people`

Users as a list of people shows them, by their names in `guild`. In
a server, the nicknames and avatars of those not known there are
asked for first, waiting a while for them.

## `Discord::pins`

A channel's pinned messages, the latest pinned first: a server's
channel, or with [`PRIVATE`] a DM.
