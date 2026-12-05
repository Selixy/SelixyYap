# `api.rs` (2)

## `Api::stall`

[`STALL`], shorter in tests.

## `DOWNLOADS`

The most files SelixyYap downloads from Discord at once. They share one HTTP/2
connection, as a browser's requests to one host do.

## `Api::preconnect`

Makes the connections to Discord's file hosts ahead of the first
downloads.

## `Api::anonymous`

Without a login, for linking one.

## `Api::learn_build_number`

Reads the web client's current build number from its page, as a
browser loads that page before the client connects, and keeps it on
disk for the next start. Once a run is enough; until then, and if the
page can't be read, SelixyYap sends the last one it knew.

## `Api::learn_build_number::READ`

The page sets it near the top; the whole page is about 75 KiB.

## `Api::relogin`

Asks with `token` from now on: Discord refreshed the login to it.

## `Api::remote_auth_login`

Trades a remote login's ticket for the login, encrypted with the key
that started it, in base64; see [`crate::remote_auth`]. Discord may
ask for a [`Captcha`] first, whose solution goes with the next try.

## `Api::logout`

Ends this login's session on Discord, as signing out of the web client
does. The token stops working.

## `Api::me`

The account the token belongs to.

## `Api::detectable_games`

Streams the games Discord detects to `file`, so no whole copy of the
list sits in memory. As Discord's desktop client does, it asks the
CDN, which answers without the list when `etag` is still its version.

## `Api::rpc_application`

The application a game's Rich Presence names, for its name, as the
desktop client asks when a game connects.

## `Api::rpc_external_assets`

Discord's media proxy's names for images a game's Rich Presence gives
by address, as the desktop client asks for them.

## `Api::rpc_assets`

The images an application uploaded, by name, for its Rich Presence.

## `Api::messages`

Up to [`PAGE`] messages of a channel, newest first, as [`Span`] says.

## `Api::message`

A message of a channel, or none once it's gone. User accounts can't
ask for one message by its id, so this asks as Discord's client does,
for the one around it, which is another message when it's gone.

## `Api::interact`

The signed-in account uses a bot's message component, submits its
modal, runs an app's command or asks for an autocomplete's choices.
Discord acknowledges this request before the app responds over the
gateway; a successful HTTP response alone is not the app's result.
Files go uploaded first, named in the body's `data.attachments`.

After a 429 it goes again once, as Discord's client sends commands
and forms again, only with `again`: the client drops a click or an
autocomplete that was limited.

## `Api::send`

Sends a message, as a reply when `options` names one in the same
channel, with uploaded files.

## `Api::send_poll`

Posts a poll, a message with nothing else.

## `Api::send_sticker`

Posts a sticker, a message with nothing else, as Discord's client
does when a sticker is clicked in its picker.

## `Api::send_from`

Sends a message of text alone from somewhere other than the
composer, saying where as Discord's client does: `context_menu` for
the link Invite to Server sends, `forwarding` for the message added
to a forward.

## `Api::forward`

Forwards message `id` of `channel`, in server `guild` if any, to
`target`, as Discord's client does: a message with no content of its
own whose reference is a forward. Discord copies the original into
it.

## `Api::profile`

A user's profile, with what they share with this account, and their
profile in `guild`.

## `Api::activity_feed`

The feed behind the member list's Activity panel, from where
`refresh_token` left off; see [`crate::activity_feed`].

## `Api::badges`

A user's levelling badges, with their levels and how far along they
are: `{"badges": [...]}`. The tooltips of a profile's badges show it.

## `Api::collectibles_product`

A shop product, such as the profile effect of a SKU, as the client
fetches it to show the effect.

## `Api::outbox`

What someone did lately, as the client fetches it for their profile's
Activity tab: `{entries: [{content_type, extra, ...}]}`.

## `Api::games`

Games by their ids, at most [`crate::widgets::GAMES_AT_ONCE`], as the
client fetches them for a profile's widgets: `[{id, name, media: {icon,
cover}, ...}]`, without those Discord doesn't know.

## `Api::wishlist`

A wishlist, its owner's or anyone's, as the client fetches it for a
profile: `{id, user_id, wishlist_items: [{sku_id, sku_name, sku, ...}]}`.

## `Api::public_applications`

Applications' public objects, with their names and icons, as the
client fetches them for activities: `[{id, name, icon, ...}]`.

## `Api::command_index`

The apps' commands under `resource`, `guilds/{id}`, `channels/{id}`
or `users/@me`: `{applications, application_commands, version}`, or
None while Discord is still building it and answers 202, as its
client then asks again a while later. See [`crate::commands`].

## `Api::request_previews`

The message that each of up to 25 message requests is waiting with,
as Discord's requests list shows it: `[{channel_id, message_preview}]`.

## `Api::accept_request`

Accepts a message request, which makes it an ordinary DM.

## `Api::ignore_request`

Ignores a message request: it leaves this account's DMs, and the
sender isn't told.

## `Api::upload`

Uploads a file to Discord's storage, as the official client does
before sending a message with it.

The upload URL is signed, so it takes no login. The file goes in
64 KiB pieces, with its length said up front, and `progress` counts each
piece as it leaves; dropping the call cuts the upload.

## `Api::discard`

Removes an uploaded file that no message used.

## `Api::delete`

Deletes a message. One Discord no longer has is as good as deleted:
another client, or a moderator, got there first.
