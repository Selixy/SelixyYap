# `permissions.rs`

Discord's permissions as a channel's or category's Permissions page
lists them (`generateChannelPermissionSpec`): its groups for each kind
of channel, in its order, with Discord's titles and descriptions for a
channel, which differ from a role's. Those only behind Discord's
experiments aren't listed.

## `channel_groups`

The groups of permissions a channel of `kind` shows, as headings with
their permissions' bit numbers.

## `channel_permission`

A permission's title and description in a channel of `kind`, as
Discord words them there; `everyone` when it's @everyone's overwrite.
