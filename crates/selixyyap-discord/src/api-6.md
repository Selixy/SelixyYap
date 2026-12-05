# `api.rs` (6)

## `Api::send_soundboard_sound`

Plays `sound` in the call `channel`, as Discord's client does: with
its emoji, and its server unless it's one of Discord's own. Discord
sends everyone there VOICE_CHANNEL_EFFECT_SEND, and plays nothing
itself.

## `Api::custom_call_sound`

Plays this account's join sound, which its settings name, for the
call `channel` it just joined, with one of Discord's emoji
animations, as Discord's client does: premium animations 10 to 15.

## `Api::download`

Downloads a file from Discord's CDN or media proxy, or the test
server, refusing anything over `limit` bytes. It waits its turn among
[`DOWNLOADS`].

## `Api::download_now`

Downloads a file as [`Self::download`] does, without waiting for a
turn: one someone opened, such as the image the viewer shows, which
shouldn't wait behind the previews and avatars a channel asks for.

## `Api::read_file`

Downloads a file without checking where it is from.

## `Api::download_into`

Downloads a file from Discord's CDN or media proxy into `file` as it
arrives, as [`Self::download`] does, returning its size.

## `Api::download_part`

Asks Discord's CDN or media proxy for a file's bytes from `from`, up
to `to` when given, as a browser asks for the part of a video it
plays: an HTTP Range request. A server that doesn't take ranges sends
the whole file, which [`FilePart::start`] tells. Refuses a file over
`limit` bytes.

## `Api::get_file`

Asks for a file, giving up if Discord doesn't answer within [`STALL`].

## `Api::send_file`

Sends a request for a file as [`Self::get_file`] does.

## `Api::next_chunk`

The next part of a file, or none at its end. Discord sending nothing
for [`STALL`] ends the download.

## `Api::execute`

Sends a request within Discord's rate limits; see [`crate::limits`].
A 429 means Discord didn't act on it, so it goes once more after the
wait Discord asks for.

## `Api::send_request`

[`Self::execute`], sent again after a 429 only with `again`.

## `GameList`

What asking for the games Discord detects found.

## `GameList::Unchanged`

The list is as the version asked with.

## `GameList::Written`

A new list went to the file, with its version.

## `checked`

Turns Discord's refusals into errors a person can act on.

## `body`

An answer's JSON body, or null.

## `refusal`

A refusal with this status and body, as an error a person can act on.

## `form_errors`

What Discord found wrong in a form it refused (code 50035), field by
field, as "Name: Must be between 2 and 100 in length."; none when it
named no field.

## `REQUESTS_CLOSED`

Discord's error codes that SelixyYap words itself.

## `context`

The X-Context-Properties header Discord's client sends: where an action
happened, as base64 JSON.

## `encoded_context`

The X-Context-Properties header of a whole context, for an action whose
context says more than where.

## `message_body`

A new message's body as Discord's client sends it, before attachments
and a reply.

## `attachments`

Uploaded files as a message's `attachments` name them.

## `post_body`

A forum post as Discord's client asks for one: the thread, and its
first message nested in it, which carries no nonce.

## `form`

A `multipart/form-data` body of text `fields` and a file, given by its
name, type and bytes, with its content type.

## `MAX_BAN_DELETE`

Percent-encodes a path segment.
The most of a banned member's messages a ban deletes: a week.

## `MAX_REASON`

Discord keeps up to 512 characters of an audit log's reason.

## `audit_reason`

Gives a moderation request the reason the audit log shows, URL-encoded as
Discord reads it; none when it's empty.

## `allowed`

Refuses a file from anywhere but Discord's CDN and media proxy, the GIF
providers and games' pictures, or the test server.

## `discord_file`

Whether `url` is on Discord's CDN or its media proxy, which serves
embeds' pictures from `images-ext-1.discordapp.net` and the like.

## `tests::a_server_tag_goes_to_its_own_endpoint`

What reaches the server when a tag is chosen and when it's taken off.

## `Api::answer`

Posts to Discord and hands back its status and body as they are, a
refusal included: signing in reads the fields Discord names in a refusal
and its captcha, which [`crate::sign_in`] decides on.
