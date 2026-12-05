# `roles.rs` (2)

## `PermissionLock::NotHeld`

None of this account's roles have it.

## `PermissionLock::WouldLose`

Turning it off would take it from this account.

## `RoleRules`

What this account may do on Roles, as of the snapshot.

## `RoleRules::top`

Its highest role's position.

## `RoleRules::roles`

Its roles, and what they give it.

## `RoleRules::without`

What it would hold without each of its roles, by id.

## `RoleRules::lock`

Why this account can't change `role`, at `position`, if it can't.

## `RoleRules::permission_lock`

Why this account can't flip `bit` on `role`, now `on`, if it can't.
