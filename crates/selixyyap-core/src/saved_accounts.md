# `saved_accounts.rs`

The saved Discord accounts, worked on while no account is signed in, as
the account list of Discord's login page does (see
`docs/discord/signed-out.md`).

## `start`

Runs one `SavedAccountsCommand` on the background runtime and hands back
its events: `Check` sends the saved accounts, then asks Discord, with each account's own login, who it
is (`GET /users/@me`) and reports each account valid or not; `Forget`
signs an account out and forgets it, then sends the accounts again.

## `accepted`

Asks Discord with the saved login (`accounts::accepted`); a login that
can't even make a client counts as refused.
