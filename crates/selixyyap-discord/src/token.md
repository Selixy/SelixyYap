# `token.rs`

The Discord logins live in the OS credential store, next to SelixyYap's
Matrix session, and never in Matrix: one entry per account, kept by
[`crate::accounts`], which also lists the accounts and names the active
one. So does the key [`crate::cache`] encrypts its files with.

## `LEGACY`

Where the single login lived before there were several accounts.
[`crate::accounts::migrate`] moves it to its account the first time it is
read, and it is still read when it can't be moved.

## `CACHE_KEY`

The key of the files [`crate::cache`] keeps, in hex. Every account's
files share it; it goes with the last account.

## `test_link`

With the test server, the link lasts while SelixyYap runs. It starts linked,
with [`crate::client::TEST_TOKEN`], unless `SELIXYYAP_DISCORD_TEST_UNLINKED` is
set, which starts it unlinked so that linking can be tried.

## `NotLinked`

No Discord account is linked on this device, which [`load`] says rather
than failing.

## `store`

Adds the account a login belongs to, or gives a known one its new login,
and makes it the active one. Its name and avatar come later, through
[`with_roster`].

## `roster`

The saved accounts, after moving the single login of earlier versions.

## `load`

The active account's login.

## `cache_key`

The key [`crate::cache`] encrypts its files with, made the first time.
With the test server, always the same one, so what a run kept shows in
the next, as with Discord.

## `with_roster`

Changes the saved accounts, with the store their logins live in: a
switch to another account, a name and avatar learned once it connected,
or an account removed. With the test server, nothing is kept.

## `forget`

Removes the active account and its login; the next one becomes active.

## `clean`

Accept the header value as copied from browser developer tools, with or
without surrounding quotes or whitespace.
