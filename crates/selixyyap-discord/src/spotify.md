# `spotify.rs`

Spotify as Discord's client follows it: Discord lends the linked account a
Spotify token, Spotify's dealer socket says what that account plays on any
device, and this session shares it as "Listening to Spotify". Spotify's
apps and libraries tell Discord nothing themselves.

The tokens stay in memory, and neither they nor the socket's address, which
holds one, go in a log or an error; nothing here derives `Debug` for that
reason. An idle socket costs one ping every 30 seconds; an account with no
linked Spotify costs nothing.

## `CONNECTION`

What a dealer message about the socket's connection id starts with.

## `IMAGE`

What the cover's address starts with; the activity keeps the rest.

## `REVOKED`

Discord's "connection revoked" refusal.

## `GRACE`

How long a song may run past its end with no word before it's taken as
over, for a player that stopped and said nothing.

## `SAME_PLAY_MS`

A player state this close to the last one is the same play, not a seek.

## `DEVICES_THROTTLE`

Device changes ask for the player at most this often.

## `SUBSCRIBE_TRIES`

Spotify answers 202 to a subscription it wants asked again, after a wait.

## `ARTISTS`

Discord's client names up to five artists, and cuts each text past 128 of
JavaScript's characters, the most an activity's field holds.

## `Accounts`

The account's Spotify links that share what they play, from READY or
Discord's list of connections.

## `Account::token`

READY's token, if it gave one; Discord lends another when it's refused.

## `Accounts::keep`

Takes in Discord's list of connections, for `me`. Returns whether what
to watch changed. A link with `show_activity` off, Discord's "Display
Spotify as your status", isn't watched. The tokens aren't compared: a
new one for the same link changes nothing.

## `start`

Follows the accounts' players, and gives the activity to share, until the
receiver goes or the accounts' sender does.

## `Endpoints`

Where Spotify is, and how soon to act, which tests shorten.

## `http`

A client of its own, so that Discord's cookies and login never reach Spotify.

## `Failed`

Why following a link stopped or paused.

## `Failed::Stop`

Discord won't lend a token for it: it was revoked or removed. It's
left be until the connections change.

## `Failed::NoToken`

Discord lent no token this time.

## `Failed::Spotify`

Spotify refused, or couldn't be reached.

## `Watch`

Following one link: a token, what's playing now, then the socket.

## `Watch::ends`

When the song on show should have ended.

## `Watch::connection`

One connection of the dealer socket: as Discord's client does, the
player comes first, which also finds out if the token still works.

## `Watch::poll`

Asks what's playing now. As in Discord's client, nothing playing and
a failure both show nothing.

## `Watch::get`

Asks Spotify with the token. As in Discord's client, a 401 asks
Discord for a new one and tries once more; that is the only time a
token is renewed, as its age isn't known.

## `events`

The events a dealer message carries.

## `open`

Opens the dealer socket, trusting what HTTPS and Discord's own sockets
trust: tokio-tungstenite's `connect_async` has no certificates of its own
here, so it can't open a `wss://` address at all. An error gives Spotify's
refusal; the log gives why it failed, but never the address, which holds
the token.

## `subscribe`

Asks Spotify to send the player's changes down this connection, trying
as often as Discord's client does.

## `body`

A response's JSON, or null for an empty one: Spotify's 204 for no player.

## `Backoff`

Reconnecting's waits, as Discord's client grows them: half a second at
first, growing by up to twice itself at random, up to a minute.

## `Player`

What's playing on the link, between player states.

## `Player::start_ms`

When the song started, in Unix milliseconds.

## `Player::ends_in`

How long is left of it.

## `Player::apply`

The activity for a player state, in Discord's client's words: none
unless it plays a song or an episode. `me` is this Discord account,
whose party it is.

## `clip`

Text for an activity, as Discord's client cuts it: past 128 of
JavaScript's characters, to 125 and an ellipsis.

## `tests::song`

`GET /v1/me/player` as Spotify answers it, cut to what's read.

## `tests::a_song_is_shared_as_discords_client_shares_it`

Word for word what Discord's client's `getActivity` puts together,
with the `type` its LocalActivityStore adds.

## `tests::Seen`

A fake of Discord's and Spotify's HTTP, answering each request by its
first line and `authorization`, and keeping both.

## `tests::dealer_connects`

Takes the next connection to a fake dealer, and the address it asked for.

## `tests::follows_the_player_through_a_lost_token_and_socket`

A whole run, over sockets: a token that has expired is renewed, a
song shows, a pause clears it, another song shows, a device change
asks the player again, and a lost socket comes back.

The player went away with its device.

## `tests::a_song_that_runs_out_clears_and_a_silent_socket_is_replaced`

READY's token goes unasked; a song that ends with no word clears, and
a socket gone silent is left for a new one.
