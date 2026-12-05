# `overwrites.rs`

Channel Permissions' draft: the channel's overwrites as Discord has
them, and those the draft changes, whole.

## `OverwriteState`

What an overwrite does with a permission: Discord's three choices.

## `OverwriteState::Neutral`

Neither: the server's roles decide.

## `OverwriteConfirm`

What Channel Permissions asks before doing it, or tells.

## `OverwriteConfirm::Remove`

Taking a role's or member's overwrite off, by its id.

## `OverwriteConfirm::Sync`

Giving the channel its category's overwrites.

## `OverwriteConfirm::DenySelf`

A change refused because it would take the permission from this
account too, with the name of the role or member it was for.

## `OverwriteRules`

What this account may change in a channel's overwrites.

## `OverwriteRules::me`

Its user id.

## `OverwriteRules::all`

It has every permission: the owner, or an administrator.

## `OverwriteRules::granted`

The channel's own overwrites give it Manage Permissions.

## `OverwriteRules::held`

Its permissions across the server.

## `OverwriteRules::locked`

Whether this account can't change what an overwrite does with `bit`,
as Discord's client decides: it may, with every permission or Manage
Permissions from the channel itself; otherwise only a permission it
holds across the server, and never Manage Permissions.

## `AddOverwrite`

Add's picker: what was typed, and the members it found.

## `Overwrites`

Channel Permissions' page.

## `Overwrites::everyone`

@everyone's id, the server's.

## `Overwrites::seen`

The overwrites the latest snapshot had, which Discord's answers to
changes can be ahead of.

## `Overwrites::original`

The overwrites as Discord has them.

## `Overwrites::edits`

Those the draft changes or adds, whole.

## `Overwrites::selected`

The overwrite shown, by its id.

## `Overwrites::names`

The names of the members with overwrites, as Discord gave them.

## `Overwrites::asked`

Members whose names were asked for.

## `Overwrites::pending`

The change Discord is taking.

## `Overwrites::draft`

The overwrites as the draft has them.

## `Overwrites::has`

Whether the draft has an overwrite for this id.

## `Overwrites::shown`

The shown overwrite as the draft has it; @everyone's is empty when
the channel has none.

## `Overwrites::with`

`overwrite` with `bit` set to `state`.

## `Overwrites::state`

What an overwrite does with `bit`, as Discord's client reads it:
allowing wins over denying.

## `Overwrites::edit`

Puts an overwrite in the draft, or takes it out where it's as
Discord has it.

## `Overwrites::to_save`

The draft's edits in an order Discord takes, one PUT at a time:
those that only give first, then this account's own, then the rest,
@everyone last. Discord checks each against what the ones before it
left, and a denied View Channel denies Manage Permissions too, so
Private Channel's deny for @everyone before the account's own allow
would lock it out of the channel halfway.

## `Overwrites::private`

Whether @everyone, as the draft has it, is denied all of `access`,
as Discord calls a channel private.

## `Overwrites::make_private`

Makes the channel private or not, as Discord's switch does: @everyone
is denied `access`, the permissions that reach the channel, or no
longer either way. Without every permission, this account keeps
`access` with an overwrite of its own.

## `Overwrites::follow`

Takes the overwrites a new snapshot has, once they differ from the
last snapshot's: a change Discord took already shows, and an older
snapshot doesn't undo it. The draft's edits stay, but for those now
as Discord has them.

## `Overwrites::took`

Takes a change Discord took, ahead of the snapshot that shows it.

## `Overwrites::unnamed`

Members with overwrites whose names weren't asked for yet, which it
notes as asked.
