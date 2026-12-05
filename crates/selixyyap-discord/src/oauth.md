# `oauth.rs`

Authorizing a Discord application from its link: adding a bot to a
server, installing an app, or letting a site sign someone in.
Discord's client previews an authorization with
`GET /oauth2/authorize` and makes it with `POST /oauth2/authorize`,
each with a query it builds from the fields it read from the link; see
https://docs.discord.food/topics/oauth2#preview-oauth2-authorization.

## `Request`

What an authorization link asks for, read from its query. Previewing
and authorizing send only these fields, as Discord's client rebuilds
its queries, so Discord is asked for exactly what the dialog shows.

## `Request::client`

The application being authorized, by its id.

## `Request::scopes`

The scopes it asks for, such as `bot` and `identify`.

## `Request::response_type`

How Discord answers, such as `code`; a plain bot link has none.

## `Request::redirect_uri`

Where Discord sends the person afterwards, when the link names
one of the application's addresses.

## `Request::code_challenge`

What the application passes through the flow untouched: its PKCE
challenge and method, its state and its OpenID nonce.

## `Request::permissions`

The permissions a bot asks for in the server it's added to; only
with the `bot` scope.

## `Request::guild`

The server the link preselects, and whether it allows another.

## `Request::user_install`

The application installs to the account rather than a server.

## `FIELDS`

The fields of a link that SelixyYap reads. A link naming one twice could
show one value and send another, so it isn't taken.

## `Request::parse`

The request in an authorization link's query; none without an
application it names by a snowflake, or when the browser should
take it: a link without scopes (an install link, whose scopes
Discord's page reads from the application's settings), one asking
for a webhook (which needs a channel picked), one with a scope
[`scope_wants`] can't put in words, or one naming a field twice.

## `Request::preview_query`

The query of `GET /oauth2/authorize`, as Discord's client builds it.

## `Request::authorize_query`

The query of `POST /oauth2/authorize`, which carries the
integration type in its body instead.

## `Request::bot`

Whether the link adds a bot to a server.

## `Request::guild_install`

Whether authorizing picks a server: installing a bot or an app's
commands to one, rather than to the account.

## `Request::controls_client`

Whether the link asks to control the person's Discord client
through RPC, which reaches nearly everything the account can do.

## `scope_wants`

What a scope lets an application do, in the words of Discord's
authorization page; none for a scope SelixyYap leaves to that page, such
as `webhook.incoming`, which needs a channel picked.

## `Guild`

A server an application could be added to, from the preview's list.

## `Guild::icon`

The address of the server's icon, if it has one.

## `Guild::can_add`

This account may add applications to the server.

## `Preview`

What an authorization shows before it's made, from
`GET /oauth2/authorize`.

## `Preview::name`

The application, what it says about itself, and its icon's
address, when it has one.

## `Preview::bot`

The bot the link would add, by the name Discord shows for it,
when it adds one.

## `Preview::authorized`

This account authorized the application for these scopes before.

## `Preview::redirect_uri`

Where Discord sends the person after authorizing, when the flow
answers with a redirect.

## `Preview::guilds`

The servers it could be added to, for a server install.

## `Preview::of`

The preview of an authorization answer, for `request`.

## `snowflake`

A Discord snowflake, as [`crate::link`] reads one.
