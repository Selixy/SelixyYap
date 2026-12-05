# `invites.rs`

Invites, as Discord's server settings list them: the server's invites,
each revoked at once with its X, and Security Actions, which pauses
invites and DMs for some hours.

## `PAUSE_HOURS`

The hours Security Actions offers to pause for, as Discord's does.

## `DEFAULT_PAUSE`

Discord's default pause.

## `InviteInput`

Something done on Invites.

## `InviteInput::Create`

Create Invite Link: the invite dialog.

## `InviteInput::Security`

Pause Invites or Enable Invites: Security Actions.

## `SecurityDraft`

Security Actions, as chosen so far.

## `SecurityDraft::was`

What it opened with: Save waits for a change.

## `InvitesPage`

Invites, as fetched.

## `InvitesPage::invites`

By their inviter's username, as Discord's list orders them.

## `InvitesPage::settings`

The server's settings, which say whether invites are paused.

## `InvitesPage::paused`

Whether invites are paused at `now`, in Unix seconds: for a while,
or by the server's `INVITES_DISABLED`.

## `InvitesPage::open_security`

Opens Security Actions with what's paused now.

## `InvitesPage::save_security`

What Save in Security Actions asks of Discord, once it changed.

## `InvitesPage::paused_now`

Discord paused or resumed; Security Actions closes, or shows why
not.
