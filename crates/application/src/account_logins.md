# `account_logins.rs`

Whether Discord still accepts each saved account's login, checked as the
account list of Discord's login page does each time it opens (see
`docs/discord/signed-out.md`).

## `Application::check_accounts`

Marks every saved account as being checked and asks the backend to check
them; only while no account is signed in.

## `Application::account_checked`

Keeps one account's answer: accepted, or refused, which the list shows as
"Please log in again."
