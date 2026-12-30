# When Discord refuses the saved login

What SelixyYap does when Discord no longer accepts an account's token, as
Discord's own client does. Read from Discord's public web client (build
700817): the gateway socket, the `AuthenticationStore`, the
`MultiAccountStore` and the `/login` page.

## The gateway closes with 4004

Discord's client marks the socket closed, never reconnects, and signs out on
its own (the same `handleLogout` as a manual log out), then shows `/login`.
It shows no message, banner or dialog.

SelixyYap does the same:

- The gateway's close reaches the session as `Closed { code: 4004 }`; the
  session stops for good with `Status::SignedOut`
  (`crates/selixyyap-discord/src/service/session.rs`). Other final close
  codes stay `Status::Offline` with their reason.
- The backend leaves the Discord session without telling Discord
  (`/auth/logout` would fail with that token), drops the active login with
  `Roster::sign_out`, sends `Event::LoggedOut` then the saved accounts, and
  stops (`crates/selixyyap-core/src/discord_refused.rs`).
- The window has no account any more, so it shows the sign-in page.

What is kept, as Discord keeps it: the account stays in the saved accounts
with its token (Discord drops only its main `token` and keeps `tokens` and
the `MultiAccountStore`), and drafts survive (`DraftStore` is spared).

## An API request answers 401

Discord's client has no global rule for a 401: the request fails and that
is all. Only the gateway's 4004 signs out. SelixyYap's API stops asking
after a 401 for that login, and leaves signing out to the gateway.

## The sign-in page with saved accounts

When accounts are saved, Discord's `/login` first shows "Choose an account"
(`chooseAccountAuthBox`, 480 px wide): the title, "Select an account to log
in with or add a new one.", the list of accounts and "Add an account".

Each time the list opens, every account's login is checked with its own
token (`GET /users/@me`): 401 or 403, no token, or an answer naming another
account marks it "Please log in again." in red. Its "Log in" opens the form;
a valid account's "Log in" switches to it. The "…" button's "Log out"
forgets the account.

"Add an account" and an invalid account's "Log in" show the usual form,
with a "Go back" button above it that returns to the list.

In SelixyYap, the list's checks and forgetting run on
`Effect::SavedAccounts` (`crates/selixyyap-core/src/saved_accounts.rs`)
while no session runs, and switching starts one with `Start::Switch`.
The window draws the list in `crates/gpui/zones/signin/src/screen/choose/`,
and "Go back" in `crates/gpui/zones/signin/src/form/password.rs`.
