# `voice_roster.rs`

Who is in a voice channel, summed up for the card its row shows under
the pointer: how many are there, and how many share their screen or
have their camera on.

## `Roster`

How many people a voice channel holds, and what they share.

## `Roster::streaming`

Sharing their screen with Go Live.

## `Roster::video`

With their camera on.

## `Roster::of`

Counts `people`. This account in the call on another client counts
as connected, without what it shares, as its row shows no icons.

## `Roster::summary`

The card's heading: `1 person`, or `3 people · 1 live · 2 cameras`;
empty for nobody.
