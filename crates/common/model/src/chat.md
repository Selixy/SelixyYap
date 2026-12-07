# `chat.rs`

What the window and the networks say to each other: rooms, messages,
people, servers, and the commands and events between them.

## `MEMBERS_CHUNK`

How many members Discord sends at a time, at least, as Discord's client
asks: five pages, or 250; a chunk this full may have more after it.

## `MAX_MESSAGE_BYTES`

The text limit SelixyYap enforces before queueing a message or an edit.

## `MAX_PREVIEW_DOWNLOAD_BYTES`

Larger downloads only get a file card, never an inline preview.

## `FOUND_PICTURES`

The pictures a pinned message's or a search result's card shows at
most; it names the rest.

## `VIEW_WIDTH`

The image viewer shows pictures up to this size, so a full-size photo
costs at most about 9 MiB while it's open.

## `DISCORD_STORAGE`

What Settings says about where a Discord login is kept. The interface
translates it where it shows it (`tr` there), since it is sent once.

## `pub use selixyyap_discord::activity::{Activities, Activity, `

What someone is doing on Discord: a game, music, a stream or a Hang
status, shared as the gateway parsed it.

## `Activity`

Only Discord says what people are doing.

## `pub use selixyyap_discord::activity_feed::{`

What the member list's Activity panel shows, from Discord's feed (`FeedEntry`, `FeedKind`, `FeedPerson`).

## `FeedEntry`

Only Discord has a feed.

## `pub use selixyyap_discord::commands::CommandIndex;`

The apps' commands a place offers, as Discord's command indexes list
them; see `selixyyap_discord::commands`.

## `CommandIndex`

Only Discord has apps' commands.

## `ChatRoom::network`

The network it's on, which its id names too.

## `ChatRoom::capabilities`

What its network lets SelixyYap do here.

## `ChatRoom::muted`

Muted in the network's notification settings: a Discord DM.

## `ChatRoom::last_read`

The timeline item of the last message this account read here, which
may not be loaded: a Discord `d:` item, ordered by its snowflake, or
a messenger's event from its read receipt.

## `ChatRoom::locked`

Listed, but this account may not read it, such as a Discord channel
its roles keep it out of.

## `ChatRoom::join_locked`

A voice channel this account may not join, which Discord lists with
a lock; its chat may still be readable.

## `ChatRoom::read_only`

Readable, but this account may not send here, such as a Discord
announcement channel.

## `ChatRoom::reacts`

What reacting this account may do here, which a Discord channel
decides apart from sending: a read-only channel may still take
reactions.

## `ChatRoom::slowed`

A Discord channel or thread whose slowmode this account waits out
between messages.

## `ChatRoom::timed_out_until`

When this account's timeout in the room's Discord server ends, in
Unix milliseconds, while it lasts.

## `ChatRoom::category`

The Discord category the channel is listed under, or for a message
request "Message requests" or "Spam"; empty for none.

## `ChatRoom::category_id`

The room id of that Discord category, which tells it from others of
the same name; shared by its channels.

## `ChatRoom::request`

A Discord message request: readable, but answered by accepting or
ignoring it before replying.

## `ChatRoom::person`

The other person in a one-to-one DM: their Discord user id.

## `ChatRoom::people`

Who is in a Discord voice channel or DM call, known without joining it.

## `ChatRoom::ringing`

Whom a Discord DM call here is ringing, other than this account.

## `ChatRoom::incoming`

A Discord DM call here is ringing this account.

## `ChatRoom::avatar`

The address of a Discord DM's picture: the other person's avatar or
the group's icon. See [`DiscordCommand::Pictures`].

## `ChatRoom::decoration`

The address of the decoration the other person in a one-to-one DM
wears around their avatar, their nameplate, and how they draw their
name.

## `ChatRoom::upload_limit`

The largest file a message here may carry, in bytes.

## `ChatRoom::presence`

A one-to-one Discord DM's other person: whether they're around, when
Discord says, and their custom status or what they're doing.

## `ChatRoom::activities`

What they're doing, in full, as their profile shows it.

## `ChatRoom::parent`

A Discord thread's channel, by room id: the thread lists under it.

## `ChatRoom::forum`

A Discord forum, whose posts show in place of messages.

## `ChatRoom::mark`

What a Discord channel's icon shows besides.

## `ChatRoom::unlisted`

A Discord server's text channel its channel list leaves out unless
it's open or mentions this account, as Discord's client does with
Show All Channels off for one this account doesn't follow; or a
thread of one.

## `ChatRoom::tag`

The server tag the other person in a one-to-one DM wears by their
name, as the DM list shows it.

## `ChatRoom::official`

The other person is Discord's official account, which the DM list marks.

## `ChatRoom::empty`

A one-to-one DM with no messages yet, where the DM list offers to wave.

## `ChatRoom::preview`

A Discord message request's latest message, when it's known.
