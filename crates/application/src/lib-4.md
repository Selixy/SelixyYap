# `lib.rs` (4)

## `AppState::browse`

Browse Channels, open in place of a server's conversation.

## `AppState::profile_panel`

Whether a one-to-one DM shows its other person's profile beside it.

## `AppState::panel_profile`

That profile, for the open DM. Shared, so a client can tell a
profile that changed from the one it showed without comparing them.

## `AppState::show_hidden_channels`

Whether Discord channels hidden from this account are listed, locked.

## `AppState::sync_discord_reads`

Reading a Discord channel in SelixyYap marks it read on Discord too.

## `AppState::reply_ping`

Whether a new reply notifies the person it replies to, until it's
switched for that reply.

## `AppState::strip_tracking`

Tracking parameters come out of the links in sent messages.

## `AppState::hide_nameplates`

Nameplates aren't fetched or shown, in member lists or on the
account's card.

## `AppState::hide_blocked`

Messages from people this account blocked don't show at all, rather
than collapsed.

## `AppState::skip_call_prompt`

A call from someone's menu starts without asking first.

## `AppState::activity_feed`

The member list's Activity panel's feed, in Discord's order: what
everyone this account knows is doing, not just one server.

## `AppState::activity_people`

Who of that feed a room's panel may show, as last answered for it.

## `AppState::activity_cards_hidden`

The panel shows its header alone.

## `AppState::cosmetics`

Which of the cosmetics people wear show, and are fetched.

## `AppState::pending_watch`

A stream to watch once its call connects and they show sharing in
it, as clicking them in the channel list asks: the voice channel and
their user id. Discord drops a watch made before.

## `AppState::pending_camera`

A video call's room: the camera goes on once its call connects.

## `AppState::nav_back`

The places visited before this one, newest last, and those stepped
back from, for the title bar's back and forward arrows.

## `AppState::nav_walking`

A step through that history is under way: it records no visit.

## `AppState::account_name`

The account's name, avatar address and connection status, where the
network gives them; a Discord-only build shows Discord's.

## `AppState::account_username`

The account's Discord username, shown in place of its status while
the pointer is on the account card.

## `AppState::account_decoration`

The decoration around the account's avatar and its nameplate, which
the account card at the bottom of the sidebar shows; Discord's.

## `AppState::profile_effects`

The profile effects fetched lately, oldest first, which the profiles
shown name.

## `AppState::account_profile`

The account's own Discord profile, for its card's banner, theme, name
and badges, once its card asked for it. `account_style` (in `account_style.rs`) gives
its display name style, unless the cosmetics settings turn name styles
off, for the account card and the accessibility settings' preview.

## `AppState::rooms`

Shared with the networks' lists they're shown from.

## `AppState::server_previews`

What the card of a server's emoji shows of it beyond its name and icon,
by server id, once Discord answered for it: how many of its members are
online, and whether Discover lists it.

## `AppState::tag_server`

What Discord last answered for a server tag's card, by the id of the
server it asked about; the card shows it while it's for its server.

## `AppState::typing`

Who else is typing, by room.

## `AppState::mention_query`

The `@` or `#` word being typed in the composer, if any: its sigil and
what follows it.

## `AppState::mention_groups`

What the selected room's messages may mention besides people: Discord's
roles, @everyone and @here, and its server's channels.

## `AppState::found_members`

Members of the selected room a search found for mentioning, beyond those
listed.

## `AppState::pictures`

Server icons and avatars that arrived, by address; those off screen
go once many have.

## `AppState::picture_changes`

Counts pictures arriving and going, so a client can tell when its own
copies of them are out of date.

## `AppState::category_changes`

Counts changes to Discord servers' categories, and to the roles that
decide who sees them, so a client can tell when
[`Application::categories`] may list others.

## `AppState::list_changes`

Counts changes to [`Self::rooms`] and [`Self::servers`], so a client
can tell when its own copies of them are out of date. Whatever
changes either counts it.

## `AppState::people_changes`

Counts changes to the people lists: [`Self::friends`],
[`Self::friend_requests`], [`Self::discord_friends`],
[`Self::discord_blocked`] and [`Self::pinned`], so a client can
tell when what it made from them is out of date without comparing
them.

## `AppState::voice_chat`

The selected voice channel shows its chat in place of its call.

## `AppState::aside`

A Discord thread shown beside the selected channel.

## `AppState::members`

The selected room's joined members, by role and then name; `None` while loading.
Shared, so a channel's kept view holds the same list, and a list that
came anew is one the UI can tell from the one it showed.

## `AppState::loading_history`

A page of earlier history is on its way.

## `AppState::history_start`

The selected room's first message is loaded, so there's no earlier
history to load.
