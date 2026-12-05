# `roles.rs`

Roles: a server's roles in their order, and one open in its editor, as
Discord's client shows them. The draft is the order and the open
role's fields; saving sends the order first, with `PATCH
/guilds/{id}/roles`, then the role, with `PATCH
/guilds/{id}/roles/{role}`, as Discord's does. Making, copying and
deleting a role, and giving it or taking it from members, happen at
once, as in Discord.

## `ROLE_NAME_LIMIT`

The longest role name Discord takes.

## `ADD_MEMBERS_LIMIT`

The most members Add Members gives a role at once.

## `ROLE_ICON_LIMIT`

The largest role icon Discord takes, in bytes.

## `DEFAULT_ROLE_COLOR`

Discord's default role colour, which it saves as none.

## `ROLE_COLORS`

The colours Discord offers a role, a bright row then a dark one.

## `RoleTab`

A tab of the role editor.

## `RolesPage`

Roles, with its draft.

## `RolesPage::original`

What Discord has.

## `RolesPage::order`

Every role but @everyone, highest first, as the draft orders them.

## `RolesPage::open`

The role open in the editor.

## `RolesPage::search`

What the list and the Permissions tab are filtered by.

## `RolesPage::confirm`

A question waiting for Yes or No.

## `RolesPage::adding`

Add Members, while it's open.

## `RoleDraft`

The role open in the editor, as its draft stands.

## `RoleDraft::emoji`

The Unicode emoji that shows in an icon's place; a picture chosen,
or none, takes its place, as Discord's client sends them.

## `RoleDraft::members`

Its members, once Discord sends them, or why not.

## `RoleConfirm`

What Roles asks before doing it.

## `RoleConfirm::Delete`

Delete Role, by id.

## `RoleConfirm::RemoveMember`

Remove member, from the open role.

## `AddMembers`

Add Members: what was searched, who it found, and who was picked.

## `RoleDraft::change`

The role as saving it would send it, or none when nothing changed.

## `RoleDraft::follow`

Takes what changed elsewhere in `now`, against `was`, where the
draft kept what `was` had.

## `RolesPage::carry`

The page as Discord now has it, keeping what `was` showed: its
searches, and the role it had open, on its tab, unless Discord's
answer opens another.

## `RolesPage::role`

A role by id.

## `RolesPage::everyone`

@everyone, the last role.

## `RolesPage::is_everyone`

Whether `id` is @everyone.

## `RolesPage::listed`

The roles the list shows, in the draft's order, which the search
filters by name, as Discord's does.

## `RolesPage::icon_editable`

Whether the open role's icon may change: the server's level gives
roles icons, and this account may change the role, which isn't
@everyone.

## `RolesPage::open_role`

The open role's original.

## `RolesPage::positions`

The roles that move, as `(id, position)`, once the draft reorders
them: every role whose place in the order differs from its
position, as Discord's client works it out, @everyone being 0.

## `RolesPage::change`

What saving would change; none when nothing does.

## `RolesPage::role_changed`

Whether the open role's draft differs from Discord's.

## `RolesPage::problem`

Why the draft can't be saved as it is.

## `RolesPage::move_role`

Moves a role to `to` in the order, below every role in `locked`'s
keeping, which can't move and nothing goes above.

## `RolesPage::follow`

Takes a role made or changed elsewhere.

## `RolesPage::forget`

Drops a role deleted elsewhere, and closes it if it was open.

## `RolesPage::copy_name`

The name Discord gives a copy of a role: " copy" added until no
role has it.

## `RolesPage::shown_members`

The open role's members the search finds, by name or username.

## `order`

Every role but @everyone, highest first.

## `sort`

Highest first, @everyone, at 0, last; ties by id, as Discord's client
breaks them.

## `RoleLock`

What a role's locks are, as Discord's client works them out for this
account.

## `RoleLock::Highest`

It's this account's highest role.

## `RoleLock::Higher`

It's above this account's highest role.

## `PermissionLock`

Why a permission's switch can't change.
