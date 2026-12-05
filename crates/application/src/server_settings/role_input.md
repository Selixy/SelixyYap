# `role_input.rs`

What Roles does with what's done to it: the role list's search and
order, the editor's tabs and fields, and what Discord's client does at
once, making, copying and deleting roles and giving them to members.

## `RoleInput`

Something done on Roles.

## `RoleInput::Search`

Filter the list by name.

## `RoleInput::Open`

Open a role in the editor, by id, or go back to the list.

## `RoleInput::Color`

One of Discord's colours, or its default for none, or any other.

## `RoleInput::Emoji`

A Unicode emoji for the role's icon, in a picture's place.

## `RoleInput::Permission`

Flip a permission, by its bit.

## `RoleInput::Move`

Move a role to a place in the list, 0 the top.

## `RoleInput::Delete`

Ask before deleting a role.

## `RoleInput::RemoveMember`

Ask before taking the open role from a member.

## `RoleInput::Confirm`

Answer what Roles asked.

## `RoleInput::AddMembers`

Open Add Members, search in it, pick or unpick someone, add those
picked, or close it.

## `Application::role_rules`

What this account may do on a server's Roles.

## `Application::role_holders`

The members holding a role, as Discord sent them, and how many hold
it, once a change to them makes it differ.

## `Application::role_candidates`

Members Add Members found for its search, without those who hold
the role already.

## `Application::server_role_changed`

A role made, changed or deleted elsewhere, or by this account,
reaching an open Roles, even while Discord takes a change: one that
fails leaves the page as Discord now has it.
