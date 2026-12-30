# `session.rs`

The gateway session: connecting, then answering SelixyYap's requests and
taking in Discord's events until the connection ends, and reconnecting.

## `Shared`

What outlasts a session: the handle's channels and what SelixyYap has on screen.

## `Shared::notes`

The notes this account has read: USER_NOTE_UPDATE changes them, and a
new session, which may have missed some, forgets them.

## `Shared::presence`

The presence this session last sent, which it identifies with again.

## `Shared::activity`

The game this account plays, as Rich Presence or detection says.

## `Shared::show_game`

Whether the account shares it, which runs or stops what finds it.

## `Shared::music`

The song this account plays, from what follows its linked Spotify,
and those links, which READY and USER_CONNECTIONS_UPDATE give.

## `Shared::inactive`

Nobody has used SelixyYap since then, in Unix milliseconds, and whether
it may show idle; see [`settings::Away`].

## `Shared::viewing`

The server and channel or thread on screen, and a thread beside it,
kept through reconnecting.

## `relogin`

Discord refreshed the login in READY, and the one SelixyYap identified with
is to go: requests, identifying again, the credential store and the
files kept all take the new one. The gateway takes it from READY itself.

## `refuse`

Answers a request while disconnected. Viewing a channel, being idle,
and sharing the game played are remembered.

## `Ended::Dropped`

Every handle was dropped.

## `trim_startup_heap`

glibc otherwise holds freed READY allocations for the entire session.
Trim once after parsing, before the session starts handling requests.

## `Session`

A connected session, and what it waits on.

## `Session::status_ends`

When the custom status ends by itself.

## `Session::mute_end`

When the soonest mute in force ends, in Unix milliseconds, and the
wait for it, after which what shows muted changes by itself.

## `Session::quiet`

When the next thread this account is in goes quiet, or its next
timeout ends, in Unix milliseconds, and the wait for it, after which
the thread stops listing or the timeout's limits lift.

## `Session::away_change`

When being away next changes the presence, in Unix milliseconds,
and the wait for it.

## `Session::previews`

Discord's answers when asked for message requests' latest messages.

## `Session::request`

Acts on a request from the handle; an error ends the session.

## `Session::place_ephemeral`

Gives an answer only this account sees the server of its channel,
which Discord may leave off it, so it isn't taken for a DM's.

## `Session::event`

Takes in a dispatched event; an error ends the session.

## `Session::ask_previews`

Sends the gateway this session's presence when it changed, and
waits for the next time being away changes it.
Asks Discord for the latest message of each message request that
shows none, 25 at a time, as its requests list does.

## `Session::show_playing`

Runs or stops what finds the game as the settings say, and shows the
game played.

## `Session::ask_connections`

Asks Discord for the account's linked services, which changed. Until
it answers, or if it can't, the links known stay.

## `Session::custom_status_changed`

Waits for the custom status as it is now to end by itself.

## `activity_changed`

A stopped activity bridge must not spin the session loop.

## `Session::mutes_changed`

Waits for the soonest mute in force now to end. The wait is set
again even for the same end, since one that elapsed would otherwise
end at once each time it's polled.

## `Session::quiets_changed`

Waits for the next thread to go quiet or timeout to end, once a
snapshot is out. The wait is set only when its end moves.

## `until`

How long until `at`, in Unix milliseconds; long when there's no `at`.

## `status_left`

How long until the custom status ends by itself; long when it doesn't.

## `tests::sent_activities`

The activities of the next presence this session sends Discord.

## `tests::the_song_joins_the_presence_and_the_links_follow_discord`

Over sockets, from READY's links and the song to what Discord hears.

## `tests::a_refused_login_signs_out_and_other_final_closes_stay_offline`

A gateway closed with 4004 signs out (`Status::SignedOut`); another final
close stays offline with its reason; any other close reconnects.
