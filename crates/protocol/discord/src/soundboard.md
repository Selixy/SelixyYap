# `soundboard.rs`

Discord's soundboard sounds this account can pick from, in the picker's
groups.

## `CATALOG_WAIT`

How long Discord gets to send every server's sounds for [`Catalog`].

## `Catalog`

Every sound this account may choose as a join sound, which needs Nitro:
Discord's own and every server's, outside any call.

## `Catalog::load`

Asks Discord for the sounds, waiting a few seconds at most for the
servers' to come.

## `Catalog::groups`

The sounds in groups, as the call's soundboard shows them.

## `grouped`

The sounds `fits` lets through, in groups as Discord's picker lists them:
the favourites, in their order, then the server `first`'s sounds, the
other servers' in the account's order, and Discord's own.
