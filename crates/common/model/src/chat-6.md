# `chat.rs` (6)

## `Profile::bio`

Their "About me", as Markdown.

## `Profile::last_seen`

When they were last seen, as a date and time, when the messenger says.

## `Profile::roles`

Their roles, highest first: Discord roles in this server.

## `Profile::created`

When they made their Discord account, as a date.

## `Profile::joined`

When they joined this server, as a date.

## `Profile::server_name`

The server `joined` is of, whose icon shows beside it: its name and
the address of its icon.

## `Profile::servers`

The servers and friends this account shares with them.

## `Profile::tag`

The server tag they wear by their name, on Discord.

## `Profile::badges`

The badges their Discord profile shows, in Discord's order.

## `Profile::bio_emoji`

The custom emoji in their bio, which show as their pictures once
those arrive; the bio names each as `:name:`.

## `Profile::note`

The note this account keeps on them, as the full profile edits it.

## `Profile::connections`

The accounts on other services their profile shows.

## `Profile::widgets`

The widgets on their Discord board.

## `Profile::wishlist_place`

Where their Discord wishlist is, if they have one that's said.

## `Profile::wishlist`

Their Discord wishlist, as far as it's been asked for.

## `Profile::board_asked`

Their board's games and applications were asked after, and came.

## `Profile::recent`

What they did lately, once asked for.

## `Profile::recent_came`

Discord's answer to it came, even an empty or failed one.

## `ProfileFrameLayer`

One picture of a profile frame; see `selixyyap_discord::profile::FrameLayer`.

## `RecentActivity`

A past thing on someone's Activity tab.

## `RecentActivity::at`

When it ended, in Unix milliseconds.

## `ProfileWidget`

A widget on a Discord board.

## `ProfileWidget::application`

The application it shows, whose name is its title once it's asked.

## `ProfileWidget::lists_games`

It lists games, rather than something shown only in Discord.

## `ProfileGame`

A game on a widget.

## `ProfileGame::icon`

The address of its picture.

## `ProfileGame::comment`

What they said about it.

## `WishlistPlace`

Where a Discord wishlist is.

## `WishlistPlace::private`

Only its owner may see it.

## `WishlistItem`

An item on a Discord wishlist.

## `WishlistItem::picture`

The address of its picture, for those that have one.

## `Wishlist`

A Discord wishlist, as far as SelixyYap has asked for it.

## `Wishlist::Unasked`

Nobody opened it yet.

## `Wishlist::Loading`

Discord is being asked.

## `Wishlist::Hidden`

Discord won't show it to this account.

## `Wishlist::Failed`

Discord didn't answer or wasn't understood.

## `ProfileConnection`

An account on another service on a profile, such as Steam.

## `ProfileConnection::kind`

The service: `steam`, `twitch`, `github`.

## `ProfileConnection::url`

Where the account is, when it can be opened.

## `ProfileConnection::since`

When the account was made, as a date, when the service says.

## `ProfileBadge`

A badge on a profile, such as HypeSquad Bravery.

## `ProfileBadge::description`

What it says on hover.

## `ProfileBadge::icon`

The address of its picture; see [`DiscordCommand::Pictures`].

## `ProfileBadge::link`

Where a click on it goes, when it goes anywhere.

## `ProfileBadge::level`

What its tooltip shows when it levels up.

## `ProfileBadgeLevel`

The level a badge has reached, as its tooltip shows it.

## `ProfileBadgeLevel::kind`

The kind of badge, above the level's name.

## `ProfileBadgeLevel::title`

The level's name.
