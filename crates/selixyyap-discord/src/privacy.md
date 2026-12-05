# `privacy.rs`

The privacy settings of the account's `PreloadedUserSettings`: who may send direct messages
and friend requests, the spam filter, and what activity is shared and where. Each group
is kept as bytes and written whole, with the fields SelixyYap doesn't know left as they were.

## `TEXT_AND_IMAGES`

`PreloadedUserSettings.text_and_images`, `notifications` and `privacy`.

## `LEGACY_SPAM_FILTER`

`text_and_images.explicit_content_filter`, the filter's older form, and `dm_spam_filter_v2`.

## `NOTIFY_ONLINE`

`notifications.notify_friends_on_come_online` and `notify_server_members_on_go_live`.

## `DM_RESTRICTED_SERVERS`

`privacy`: the servers whose members may not send direct messages, and whether new servers
start that way (the older boolean and its `BoolValue` form).

## `FRIEND_SOURCES`

`privacy.friend_source_flags`, a `UInt32Value`.

## `ACTIVITY_RESTRICTED_SERVERS`

`privacy`: the servers where the activity is hidden, and how new servers start.

## `REQUESTS_RESTRICTED_SERVERS`

`privacy`: the servers whose direct messages never go to message requests, and whether new
servers start that way.

## `MUTUAL_FRIENDS`

What may send friend requests: friends of friends, members of the servers, anyone else.

## `SpamFilter`

What the spam filter keeps out of the main inbox.

## `Sharing`

The servers where the activity is shared when a server doesn't say otherwise.

## `Scope`

Where a permission applies: the default for every server, with the servers joined so far
when they follow it, or one server.

## `Change`

A change to the settings.

## `Privacy`

The groups of settings as Discord last sent them.

## `in_text`

Whether `change` is made in `text_and_images`, the message the display's changes are made
in too.

## `write`

Base64 settings holding the whole group `change` is in, from `current`, the account's
settings, with the change made. A PATCH puts each top-level field it carries in place of
the old one, so the rest of the group has to come along.

## `Privacy::update`

Learns the groups settings carry, all or some of them, in base64: READY's
`user_settings_proto` or a USER_SETTINGS_PROTO_UPDATE.

## `Privacy::apply`

Shows a change as made, until Discord says the settings.

## `Privacy::spam_filter`

The spam filter, from the newer setting, else the older, else Discord's recommendation.

## `Privacy::dms_allowed`

Whether members of a server, or of every server by default, may send direct messages.

## `Privacy::message_requests`

Whether direct messages from people who may not be known go to message requests, rather
than reaching the inbox, for a server or by default; false while direct messages are off.

## `Privacy::friend_sources`

Who may send friend requests, as the flags [`MUTUAL_FRIENDS`], [`MUTUAL_GUILDS`] and
[`NO_RELATION`] add up.

## `Privacy::sharing`

Where the activity is shared in servers joined later.

## `Privacy::hidden_in`

The servers where the activity is hidden.

## `Privacy::notify_online`

Whether friends are notified as the account comes online, and as it starts streaming.
