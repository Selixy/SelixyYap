# `link.rs`

Discord's own links that SelixyYap can open without a browser.

## `WEB_HOSTS`

Discord's web hosts besides `discord.gg` whose channel, invite and
profile paths name the same places in every client. A subdomain or a
look-alike host is not Discord for this purpose.

## `Route`

A place in Discord named by one of Discord's links.

## `Route::Invite`

A server invite, by its code.

## `Route::Authorize`

Authorizing an application, by its link's query.

## `Route::Gift`

A gift, such as Nitro, by its code.

## `Route::Event`

A server's scheduled event, by the server and the event. A link to
one occurrence of a recurring event names the whole series.

## `Route::DirectMessages`

Direct messages.

## `Route::Server`

A server, without naming a channel.

## `Route::Channel`

A server channel or DM; `@me` is the guild of a DM.

## `Route::Message`

A message in a server channel or DM.

## `Route::User`

A person's profile.

## `parse`

The route a Discord link names, when SelixyYap can open it itself.

This takes Discord's web links, `discord://-/...` app links, and the
same paths under `selixyyap://` for a caller handing a link to SelixyYap.
It deliberately leaves pages SelixyYap has no screen for, such as the
shop and server templates, for their own handling or the browser.

## `parse_written`

[`parse`]'s route, with the link as the URL standard writes it: a
space or another character a URL can't hold comes percent-encoded, so
the link passes on as one word.

## `on_discord`

Whether `link` is a web page on one of Discord's own hosts, such as
where Discord sends someone after authorizing an application.

## `web_host`

Whether a web link's host is one of [`WEB_HOSTS`], with or without
`www.`.

## `segments`

A link's path parts, with one trailing slash left off. An empty part
anywhere else makes it no route of Discord's.

## `place`

The guild part of a channel link: a server's snowflake, or `@me` for
a DM. Discord's other pseudo-guilds name screens SelixyYap has no
equivalent for.

## `snowflake`

A Discord snowflake: decimal digits that fit in the 64 bits Discord
gives them. This accepts the short ids of tests as readily as today's
nineteen-digit ones.
