# `own_activity.rs`

The game this account shares: what a game says over Rich Presence, or
else the game detection finds. The account's `show_current_game` setting
turns both on and off; the custom status stays apart from them.

## `Playing`

The game the account shows it plays.

## `Playing::started_ms`

When it started, in Unix milliseconds, when the game says.

## `Playing::of`

The game an activity names, if it names one.

## `start`

Runs detection and Rich Presence while `shown` holds, and gives the
activity they make, until the receiver goes.

## `hidden`

Waits for sharing to stop. Once the session is gone, the activity's
receiver goes with it, which ends [`combine`] instead.

## `merge`

Puts what this session shows in `presence`, in the order Discord's client
sends it: the custom status, the game, then the music.
