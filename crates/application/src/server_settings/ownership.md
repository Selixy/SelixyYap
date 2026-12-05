# `ownership.rs`

Delete Server and Transfer Ownership, as Discord's client offers them to
a server's owner: deleting it, from the settings' sidebar, and giving it
to a member, from their menu on Members. Two-factor authentication
confirms either when the owner has it on; without it, typing the
server's name confirms deleting it, and a code Discord emails giving it
away. Unlike Discord's, each dialog waits for Discord's answer and shows
why not.

## `OwnershipInput`

Something done in Delete Server's or Transfer Ownership's dialogs.

## `OwnershipInput::Delete`

Delete Server, from the sidebar.

## `OwnershipInput::Transfer`

Transfer Ownership to a member, by user id, from their menu.

## `OwnershipInput::Type`

The server's name, or the code Discord emailed, as typed.

## `OwnershipInput::Agree`

The acknowledgement's box.

## `OwnershipInput::Resend`

Have Discord email the code again.

## `Ownership`

One of the two dialogs, while it's open.

## `DeleteAsk`

Delete Server's dialog.

## `DeleteAsk::by_name`

Without two-factor authentication, the server's name must be typed.

## `DeleteAsk::wrong`

What was typed isn't the server's name: "You didn't enter the server
name correctly", until the next try.

## `TransferAsk`

Transfer Ownership's dialog.

## `TransferAsk::to`

The new owner.

## `TransferAsk::agreed`

The box acknowledging they'll own it.

## `TransferAsk::verified`

A Verified or Partnered server, which Discord's client won't give
away.

## `TransferAsk::code`

The code Discord emailed, once it has: what's typed, and whether
another is on its way or came.

## `TransferAsk::ready`

Whether Transfer Ownership may go.

## `Application::may_give_up`

Whether this account may delete a server or give it away: as its
owner, with two-factor authentication on if its moderators need it,
as Discord's client decides.

## `Application::own_mfa`

Whether this account has two-factor authentication on.

## `Application::own_email`

Whether Discord can email this account a code.

## `Application::may_transfer_to`

Whether the open Members offers to give its server to `user`: not
this account, nor a bot.

## `Application::ownership_input`

Something done in Delete Server's or Transfer Ownership's dialogs.

## `Application::server_deleted`

Discord deleted the server, which closes its settings, or didn't.

## `Application::server_transferred`

Discord gave the server away, which closes its settings, as
Discord's client closes them, or didn't.

## `Application::server_pincode_sent`

Discord emailed the code, which the dialog then asks for, or another,
or didn't.
