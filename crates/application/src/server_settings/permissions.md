# `permissions.rs`

Discord's permissions as a role's Permissions tab lists them: its
groups, in its order, with Discord's titles and descriptions. Those
Discord shows only in some servers say where; those only behind its
experiments, or on servers that sell subscriptions, aren't listed.

## `PermissionGroup`

A group of permissions under its heading.

## `PermissionInfo`

A permission as its switch shows it.

## `PermissionInfo::bit`

Its bit's number in Discord's permissions.

## `PermissionInfo::community`

Discord lists it only on Community servers.

## `PermissionInfo::warning`

A warning after the description, in bold.

## `ROLE_PERMISSIONS`

A role's permissions, as Discord's Permissions tab groups them.
