# `lib.rs` (14)

## `Application::keep_emoji_pictures`

The custom emoji pictures the open picker holds that aren't among
`keep`, the ones near what it shows, nor shown elsewhere, let go of
as it scrolls: an account's emoji cost memory only as far as the picker
asks for ahead, however far it scrolled. Nothing on screen changes, so
nothing is laid out again.

## `Application::cache_emoji_pictures`

Fetches custom emoji pictures to disk once per URL this session, at
startup and when the picker opens. Existing cache entries are read by
the fetcher without a network request; a partially populated cache must
not prevent the rest of the account's emoji from being fetched.

## `Application::unload_emoji_pictures_but`

Lets go of the custom emoji pictures but `keep` and those shown
elsewhere; see [`Application::unload_emoji_pictures`]. Says whether
any went, and gives the ones asked for that hadn't come.

## `Application::call_off_pictures`

Calls off the downloads of `urls`, which nothing will show.

## `Application::keep_picture`

Keeps a picture that arrived, and once more than [`KEPT_PICTURES`]
have, forgets those off screen, which are asked for again when they
show. So that pictures on screen don't make it go through them each
time one arrives, it waits for twice as many as it kept last. Custom
emoji stay: the emoji picker asks for hundreds at once, and they're
small. They don't count towards when the others go, or the emoji of a
few servers would let thousands of avatars pile up.

## `Application::without_blocked`

`messages` as the timeline shows them: without those from people
this account blocked when they're hidden. The whole timeline is kept
aside then, sharing its messages, to show them again.

## `Application::alert`

A notification titled as Discord's client does: the person alone in a DM, else
"person (group)", "person (room)" or "person (#channel, server)".

## `Application::discord_gradient`

The gradient the Discord account's client theme paints the window's
grounds over; none without one.

## `Application::discord_nitro`

Whether the Discord account has Nitro, which join sounds need.

## `Application::emoji_server`

The server whose emoji this is, by its server id, when it is one's this
account is in; an emoji's card names it.

## `Application::emoji_sets`

Every custom emoji of every server the account is in, by server, the
room's own server first, each saying whether this account may use it in
the room it is looking at. The picker shows all of them, the ones it may
not use greyed as Discord's does; everything else uses
[`Application::usable_emoji`].

## `Application::visible_message_emoji`

Emoji in the timeline and thread rows reported by the UI's viewports.
Those reports already include their short scroll margins. Animation
pins must not cover the entire loaded history: picker downloads could
otherwise make off-screen message animations unevictable.

## `Application::emoji_by_id`

The custom emoji among `ids`, as [`Application::emoji_sets`] has them,
each saying whether this account may use it in the selected room, made
for those alone: the picker asks for the ones near what it shows each
time a row scrolls in, and making every server's emoji for that cost
more than the scroll did.

## `Application::usable_emoji`

The custom emoji this account may use in the selected room, by server, the
room's own server first: with Nitro every server's, and without it only
that server's, none animated.

## `Application::frequent_reactions`

The `count` reactions this device adds most, then the defaults.

## `Application::wanted_pictures`

Asks for the pictures a picker draws that are not on screen.

## `Application::favorite_emoji`

An emoji's star: puts it among the Discord account's favourites, last,
or takes it out, as Discord's client does, which keeps at most
[`selixyyap_discord::frecency::MOST_FAVORITE_EMOJIS`]; every client of the
account shares them.

## `Application::remember_reaction_uses`

Restore counts kept from [`Self::reaction_uses`], keeping any higher count.

## `Application::remember_view`

Keeps the Discord channel on screen as it is, to show again at once.

## `Application::last_channels`

Each server's last selected channel, by server ID, and the last open
DM under [`DMS_KEY`], for an adapter to keep across runs.

## `Application::remember_channels`

Restore channels kept from [`Self::last_channels`]. A channel selected
during this run wins, and a channel no longer joined is skipped on
navigation. The run opens on Contacts, whatever page the last one ended on.

## `DMS_KEY`

The key the last open DM is kept under beside the servers' channels.
