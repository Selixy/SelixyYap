# `service.rs` (6)

## `Discord::search`

A page of the messages a search finds, the newest first, from the
`offset`th: in the DM `channel` with [`PRIVATE`], or across a server.
`text` is what the search box took, filters and all; see
[`search::Query`]. Discord indexes a DM or a server the first time
it's searched, and asks to be asked again until it has.

## `Discord::channel_named`

The id of a server's text channel by its name, the same letters
first, as `in:` names it.

## `Discord::person_named`

The id of someone a search's `from:` or `mentions:` names: in a
server, the member Discord finds by it, as its search box asks; in
DMs, someone SelixyYap knows by it. One called exactly that comes first.

## `Discord::create_group`

Makes a group DM with `users`; returns its channel id. The DM list
has it once Discord's CHANNEL_CREATE arrives.

## `Discord::add_to_group`

Adds `users` to a group DM, one at a time, as Discord's client does.

## `Discord::send`

Sends a message, or a reply in the same channel as `options` says,
with files given as their names and contents. `progress`, when given,
hears how many of the files' bytes have gone, all files together.

## `Discord::upload`

Uploads files for a message in `channel`, given as their names and
contents, all at once as Discord's client does; if one fails, the
others are thrown away. Each file goes up in pieces that `progress`
counts.

## `Discord::discard`

Throws away uploads no message took.

## `Discord::post_in_forum`

Posts in a server's forum, as Discord's client does: a post named
`title` with the forum's tags by id, archiving after the forum's
default quiet, or three days, and a first message of `content` and
files, given as their names and contents, uploaded to the forum.
Returns the post's id; it lists once Discord's THREAD_CREATE comes.

## `Discord::send_poll`

Posts a poll in `channel`, of `guild`. The gateway shows it.

## `Discord::forward`

Forwards message `id` of `channel`, in `guild`, to `target`, in
`target_guild`, as Discord's client does; `silent` notifies nobody.
The gateway shows it.

## `Discord::send_forward_note`

Sends the text added to a forward after it, as a message of its own:
Discord takes no text with a forward.

## `Discord::pin`

Pins a message, or unpins it. The gateway's MESSAGE_UPDATE says so too.

## `Discord::profile`

A user's profile, in a server or with [`PRIVATE`] outside any. One
fetched in the last few minutes is given again. Otherwise `kept` gets
the one fetched last, if there's one, even before SelixyYap started,
to show while Discord answers.

## `Discord::keep_profile`

Learns what a profile Discord sent says of names and roles, and keeps
it, in memory and on disk, as [`Self::profile`] gives it again.

## `Discord::badge_levels`

Adds the levels of a profile's badges, the details its tooltips show,
to `badges` and to the copy kept of the profile. They come from a request
of their own, which Discord answers more slowly than the profile, so the
card doesn't wait for it: this runs once it is on screen. It asks once
for each kept profile, which then has the levels. Whether any badge has
a level now.

## `Discord::member_face`

A member's nickname and avatar in a server, as Names knows them.

## `Discord::stepping_up`

Does `work`, and when Discord holds it back for two-factor
authentication, asks the person with [`Live::MfaRequired`] and does
it again once they confirm, as Discord's client does. Cancelling
fails it. `work` may send several requests; each carries the token.

## `Discord::finish_mfa`

Confirms a prompt of [`Live::MfaRequired`] with a code, password or
backup code; the request waiting on it goes again. A confirmation
Discord refuses fails here and leaves the prompt open.

## `Discord::send_mfa_sms`

Has Discord text a code for a prompt; the phone number it went to,
partly hidden, comes back.

## `Discord::cancel_mfa`

Gives up on a prompt; the request waiting on it fails.

## `Discord::own_profile`

This account's own profile, for its editor, fetched afresh: in
`guild`, or its main one.

## `Discord::own_profile_and_card`

[`Self::own_profile`], and for the main profile also the profile the
account's card shows, from the same answer, kept as [`Self::profile`]
keeps it: after a save, the card shows what was saved without asking
Discord a second time.

## `Discord::save_server_profile`

Changes this account's profile in a server as Discord's client
does: `member`'s fields, its nickname and avatar, go to its member
object, then `profile`'s, its banner, bio and pronouns, to its
server profile, each only when it has any. GUILD_MEMBER_UPDATE
brings the member's change back; the rest has no gateway event.

## `Discord`

As for the main profile, what went through is kept no longer.

## `Discord::guild_profile`

A server's profile, for its settings' Server Profile page.

## `Discord::tag_server`

What a server tag's card shows of the server it's from, from the
server's profile, which Discord shows to its members and to anyone for
a server it lists publicly; none for a server it keeps private. An
answer, or that refusal, from the last minute is given again rather
than asked for, as Discord's client does; a failure is not kept.

## `Discord::save_guild_profile`

Changes a server's profile with `body`'s fields, as Server Profile's
Save Changes does, giving it as it now stands; GUILD_UPDATE follows.

## `Discord::guild_settings`

A server's settings, for its Engagement and Boost Perks pages.

## `Discord::save_guild_settings`

Changes a server's settings with `body`'s fields, giving them as
they now stand; GUILD_UPDATE follows.

## `Discord::bans`

Up to [`api::BANS_PAGE`] of a server's bans, after a user's id.

## `Discord::search_bans`

Bans' search: the first name in `query` and every user id in it,
split at commas, as Discord's client splits it.

## `Discord::audit_log`

A page of a server's audit log, as Discord sends it; see
[`Api::audit_log`].

## `Discord::members_search`

A chunk of Members' search; see [`crate::api::Api::search_members`].

## `Discord::create_emoji`

Adds a custom emoji, `image` a data URI; gives back the emoji.

## `Discord::create_sticker`

Uploads a sticker: its name, related emoji and description, and the
file by its name, type and bytes.
