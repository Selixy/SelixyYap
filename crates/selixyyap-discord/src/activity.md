# `activity.rs`

What someone is doing, from their presence's activities, as their
profile shows it: a game, music, a stream or a Hang status, with its
pictures and times. A custom status shows on its own line, as
[`crate::member_list::activity`] writes it, so it isn't one of these.

## `Activities`

Someone's activities, shared from the gateway event to the profile card.

## `MOST`

The most activities kept for one person; Discord's profile shows a few.

## `ICON`

What an application's icon's address starts with until Discord says
which picture it is; [`crate::service::Discord::download`] asks.

## `Kind::Hang`

A Hang status, which Discord shows while they're in voice.

## `Activity`

One activity, its text trimmed and its pictures as addresses.

## `Activity::name`

The game, the app, or a Hang status's words.

## `Activity::party`

How many are in their party, and how many it holds.

## `Activity::party_id`

Their party's id, which those playing together share; Active Now
gives them one card.

## `Activity::start`

When it started and when it ends, in Unix milliseconds.

## `Activity::large_image`

The addresses of its large and small pictures, and what they name.

## `Activity::url`

A stream's address, such as its Twitch channel.

## `Activity::link`

What its title opens: a Spotify song's page.

## `Activity::emoji`

A Hang status's emoji: Unicode, or a custom one as `<:name:id>`.

## `Activity::line`

The line Discord shows under a name for it, as for a member with no
custom status, such as "Playing Factorio"; none for a Hang status.

## `Activity::spotify`

Spotify's song, as Discord's card shows it: titled by the song, then
by whom and on which album.

## `Activity::heading`

What Discord heads its card with, such as "Listening to Spotify".

## `Subline`

How the one line under a name shows an activity, as Discord's member list
does: a small icon for its kind, then the custom status after a bullet,
or the activity's own name when there is no custom status.

## `Subline::icon`

0 for none, then 1 a controller (playing), 2 a music note
(listening), 3 a screen (watching), 4 a camera (streaming) and 5 a
trophy (competing).

## `Subline::bullet`

A bullet follows the icon: the line is a custom status.

## `Subline::name`

What replaces the line, the activity's name; none keeps the line.

## `subline`

The [`Subline`] for someone's activities and the line
[`crate::member_list::activity`] wrote for them.

## `activities`

The activities of a presence, but a custom status, in Discord's order.

## `elsewhere`

What another of this account's sessions shows: the first active session
but `own` of the gateway's list, as READY's `sessions` and
SESSIONS_REPLACE give it.

## `own`

This account's own activities as Discord's client shows them: what this
session sends and what another session does, each once, in the order
of anyone's, with one game at most.

## `spotify_link`

A Spotify song's or episode's page, from the activity's `sync_id`, as
Discord's client opens it from the title.

## `time`

A timestamp, which Discord sends as a number or a string of one.

## `hang_words`

A Hang status's words for one of Discord's preset states.

## `custom_emoji`

An emoji object as a status writes it: Unicode, or `<:name:id>`.

## `image`

The address of an activity's picture from its key: an application's
asset, an image through Discord's media proxy, or Spotify's, YouTube's or
Twitch's. Anyone may set these keys, so only plain ones resolve.

## `asset`

The address of a picture from its key; see [`image`].

## `application_icon`

An address standing for an application's icon, once it's named by id.

## `icon_application`

The application whose icon an address of [`ICON`] stands for.

## `icon_url`

The address of an application's icon, from its public object.

## `small_picture`

The address of a smaller copy of an activity's picture, for where it shows
small: decoded, Spotify's 640px cover takes 1.6 MiB and its 64px one 16 KiB.
YouTube's thumbnail goes from 480px wide to 120px, and the media proxy's
picture to 96px. An address of Discord's own CDN is 160px already.

## `outside_picture`

Whether `url` is a picture an activity may show from outside Discord:
Spotify's covers, YouTube's thumbnails or Twitch's previews.
