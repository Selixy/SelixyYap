# `join.rs`

Joining a Discord server by an invite: Join a Server, from the "+" at the
foot of the server rail, takes a pasted link or code, and a clicked
invite link opens the same dialog with it. Either looks the invite up
and shows its server before anyone joins; joining waits for the click.

## `JoinDialog`

The Join a Server dialog, while it's open.

## `JoinDialog::code`

The code of the invite looked up or shown.

## `JoinDialog::preview`

What the invite shows, once Discord answered.

## `JoinDialog::member`

This account is in the server already, so the dialog opens it.

## `JoinDialog::from_link`

A clicked invite link opened the dialog, which then has no field.

## `JoinDialog::captcha`

The page with the captcha Discord asked for before joining.

## `JoinDialog::form`

The server, joined, asks new members to fill in its form first,
which SelixyYap leaves to Discord's web app at this address.

## `Application::open_join`

Opens Join a Server, empty; nothing without a linked Discord account.

## `Application::find_invite`

Looks up the invite in what someone typed or pasted into Join a
Server.

## `Application::open_invite_link`

Opens the dialog for a clicked invite link, by its code, and looks
the invite up.

## `Application::join_server`

Joins by the invite the dialog shows, or opens its server for a
member.

## `Application::open_join_captcha`

Opens the captcha Discord asked for again, as linking's does.

## `Application::open_join_form`

Opens the server's form in Discord's web app, and closes the dialog.

## `Application::open_joined`

Closes the dialog and opens the invite's channel, now or once it
lists, or else its server.

## `typed_code`

The invite code in what someone typed, as Discord reads it.
