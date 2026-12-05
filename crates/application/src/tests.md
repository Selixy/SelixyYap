# `tests.rs`

The application's tests, one file per area in `tests/`. What more than
one area builds on is here.

## `owned`

Copies of the rooms or servers a list shares, as a network sends them.

## `timeline`

Rows as a backend sends them.

## `window`

Messages in `direction` arrived; with `present` they reach the newest.

## `start`

The first page of history arrived.

## `discord_server`

A Discord server where Alice, "1", is a Mod: a category holding
#general and #news, where @everyone may not send, roles below and above
hers, and her notification settings, which hide muted channels.

## `change_server`

`app`'s Discord snapshot again, with its first server changed by `change`.

## `marked`

`server` with `marks` for the channels they name by id, and the
defaults for the rest.

## `change_marks`

Changes this account's marks in the first server, as a snapshot would.
