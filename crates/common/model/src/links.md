# `links.rs`

Web addresses in message text become links the reader can click.

## `LEAVE`

What a masked link leads to instead of its address: a click asks before
opening the address that follows.

## `NITRO`

Where Discord's client sends someone to get Nitro.

## `LOGIN`

Discord's login page in the browser, for what SelixyYap's sign-in page
leaves to it: a forgotten password, a passkey.

## `REGISTER`

Where the sign-in page's Register link goes.

## `SHOP`

Discord's shop.

## `PERMISSIONS_HELP`

Discord's help article on roles and permissions, linked under the roles
list of the server settings.

## `linkify`

Turns bare web addresses in Markdown into links, leaving code, existing
links and HTML alone.

## `escape_html`

Markdown with the HTML in it escaped, so it shows as typed rather than
styling the text around it.

## `mark_masked`

Markdown whose links show other text than where they go, such as
`[discord.com](https://evil.example)`, leading to [`LEAVE`] and the
address instead, so a click asks before going there.

## `shows`

Whether a link's text is its address, with or without the scheme or a
trailing slash.

## `leave`

Where a link given apart from its text goes, as a bot's link button or an
embed's title: [`LEAVE`] and the address when the text shows another
place, as [`mark_masked`] does in Markdown.

## `masked`

The address a masked link from [`mark_masked`] goes to, when it's one
SelixyYap opens.

## `host`

A web address's host, as `example.com` in `https://user@example.com:8/a`.

## `plain_with_links`

Plain text as Markdown with its web addresses as links, or `None`
without any.

## `openable`

Whether SelixyYap opens a clicked link: only web pages, never local files or
other programs. A name and password before the host, as in
`https://discord.com@evil.example`, and invisible or direction-changing
characters only serve to make a link look like it goes somewhere else.

## `hidden`

Unicode's format characters that matter in a link: zero-width ones,
and those that change the direction text reads in.

## `escape_markdown`

`text` with Markdown's punctuation escaped by backslashes, so it shows
as typed.

## `escape_linked`

Text as typed for Markdown, its web addresses left whole and linked:
escaping first would break them, so they are found in the raw text.

## `without_tracking`

`text` with the tracking parameters taken out of its web addresses:
those that only tell a site or an advertiser who shared a link and
where it was clicked. The rest of each address stays as typed.

## `untracked`

`link` without its tracking parameters, or `None` when it has none.

## `tracks`

Whether a query parameter named `name` on `host` only tracks: the
campaign tags any site gets, the click ids ad networks add, and the
share ids a few big sites add to links copied from them.

## `addresses`

Byte ranges of `http://` and `https://` addresses, without the
punctuation that usually follows one in a sentence.
