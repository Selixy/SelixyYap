# `tracker.rs` (2)

## `Tracker::previews`

Each message request's latest message, by channel id, and the
requests whose message was asked of Discord.

## `Tracker::streams`

The RTC server of each stream this account shares or watches, by key.

## `Tracker::viewing`

The channel or thread on screen, and a thread beside it, each of
which lists while it shows though this account isn't in it.

## `start_time`

When a voice channel's session started, in Unix seconds, as Discord
writes it: VOICE_CHANNEL_START_TIME_UPDATE gives seconds, and CHANNEL_INFO
is documented as an ISO 8601 time, so either is read; `null` is none.

## `premium_type`

A user's Nitro from their user object, as [`Account::premium_type`].

## `Tracker::keep_unavailable`

Keeps what `earlier` knew of servers READY gave as unavailable, as it
gives only their ids.

## `Tracker::keep_thread`

Keeps the thread `channel` of `guild`, on screen, if `earlier` knew
it and READY, which lists only the threads this account is in,
didn't.

## `Tracker::put_thread`

Learns of a thread from its channel object.

## `Tracker::set_server_list`

Puts the servers in `list`'s order and folders, giving how they were.

## `Tracker::place`

Puts a server's channels and categories where `placements` say,
giving where they were.

## `Tracker::apply`

Applies one dispatched event; returns whether anything visible changed.

## `Tracker::sessions`

Takes in the list of this account's sessions; returns whether what it
shows it doing changed.

## `Tracker::shows_here`

Takes in what this session sends Discord it's doing; returns whether
what the account shows changed.

## `Tracker::apply_servers`

In a DM or group DM call.

Calls in DMs and group DMs. Discord sends one for each call
going on when SelixyYap connects, as its capabilities ask.

A DM moves to the top of the list with each new message.

## `Tracker::moved`

Where a call or stream this account is in went, from a server update
that no join or stream waited for: Discord moved it to another server.

## `Tracker::voice_channel`

The voice channel this account is in, in `guild`.

## `Tracker::in_voice_here`

Whether this account's voice state in `guild` belongs to this
session, so that leaving there ends this session's call rather than
another client's.

## `Tracker::voice_start`

Notes when a voice channel's session started, or with none that it
ended; returns whether that changed.

## `Tracker::elsewhere`

Whether a voice state of this account is another client's.

## `Tracker::put_private`

Adds a DM or group DM from a channel object, learning the users it
carries.

## `Tracker::shows_presence`

Whether the snapshot shows `user`'s presence: the DM list shows the
person of each one-to-one DM, and the friends list each friend.

## `Tracker::in_private`

Whether `user` is in a DM or group DM with this account.

## `Tracker::previews_wanted`

Message requests whose latest message is neither known nor asked
for, which count as asked for now. Previews of what's no longer a
request go.

## `Tracker::put_previews`

Takes in Discord's supplemental data for message requests,
`[{channel_id, message_preview}]`; returns whether a preview changed.

## `Tracker::preview`

Keeps a message in a message request as its preview, unless a newer
one is; returns whether the preview changed.

## `Tracker::unpreview`

A message request's preview was deleted: it's asked for again.

## `Tracker::presence`

Learns someone's presence; returns whether it changed.

## `Tracker::group_members`

A group DM's members by name, as Discord lists them.

## `Tracker::notifies`

Whether a new message should notify this account. Message requests and
spam don't, and nothing does while its status is Do Not Disturb.

## `Tracker::settings`

Learns the status from settings, all or some of them, in base64.

## `Tracker::display_settings`

Learns how things show from settings, all or some of them.

## `Tracker::server_mut`

A server to change, copied first if a snapshot shares it.

## `Tracker::sort_servers`

Orders the servers as the account's server list does. Those its
settings don't list yet go first, the latest joined first, as Discord
shows a server just joined.

## `Tracker::view`

Takes in the channel on screen; returns whether what lists changed,
which it does when a thread comes or goes.

## `Tracker::beside`

Takes in the thread shown beside the channel on screen, or that
none is; returns whether what lists changed.

## `Tracker::listed_channel`

The channel whose member list shows for a channel: a thread's
channel, as Discord sends no list for a thread.

## `Tracker::readers`

Who can read a server's channel; see [`ready::Server::readers`].

## `Tracker::own_presence`

The presence this session shows, as the settings say, and `away`.

## `Tracker::relationship`

Learns a relationship object: a friend, or someone who no longer is one.

## `Tracker::people`

The lists of people a snapshot gives: those that stayed the same
since the last are shared with it.

## `Tracker::friend_requests`

Friend requests waiting for an answer, incoming then outgoing, the
newest first.
