# `oauth.rs`

Authorizing a Discord application from a clicked authorization
link: adding a bot to a server, installing an app, or letting a site
sign this account in. What it asks for shows first, and authorizing
waits for the click — even when Discord would skip asking because
the account authorized it before.

## `OAuthDialog`

The authorization dialog, while it's open.

## `OAuthDialog::query`

The query of the link that opened it, which authorizing replays.

## `OAuthDialog::preview`

What the authorization shows, once Discord answered.

## `OAuthDialog::guild`

The server picked for a server install, by its Discord id.

## `OAuthDialog::done`

Authorized, with nowhere else for Discord to send the person, or
with an address SelixyYap doesn't open.

## `OAuthDialog::next`

Where Discord sends the person next, when that isn't a web page,
such as an app's own `myapp://` address: SelixyYap shows it to copy
and never opens it, as it opens no such link in a message.

## `Application::open_oauth_link`

Opens the dialog for a clicked authorization link, by its query,
and looks the authorization up.

## `Application::choose_oauth_guild`

Picks the server a server install goes to, when the link allows
picking and this account may add applications there.

## `Application::authorize_oauth`

Authorizes what the dialog shows, in the server picked.

## `on_discord`

Whether an address is a page on one of Discord's own web hosts.
