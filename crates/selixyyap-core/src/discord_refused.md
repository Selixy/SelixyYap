# `discord_refused.rs`

What the backend does when Discord refuses the active account's login,
copied from Discord's web client (see `docs/discord/signed-out.md`).

## `refused`

Discord's gateway closed with 4004: it refused the active account's login.

## `sign_out`

What Discord's client does on that close: the active login is dropped and
the account stays in the saved accounts with its token, so the login page
offers it under "Choose an account" with "Please log in again."
