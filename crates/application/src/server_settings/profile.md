# `profile.rs`

Server Profile: the server's name, icon and description, as Discord's
client shows them on that page and saves them with `PATCH
/guilds/{id}/profile`.

## `NAME_LIMIT`

The longest name and description Discord takes, in characters, and the
shortest name.

## `SettingsText`

A text of a settings page.

## `ProfilePage`

Server Profile, with its draft.

## `ProfilePage::original`

What Discord has.

## `ProfilePage::follow`

Takes a name or icon changed elsewhere, unless the draft changed it.

## `ProfilePage::icon`

The icon as it would be saved: its address, a new one's preview, or
neither.

## `ProfilePage::problem`

Why the draft can't be saved as it is: a name too short or long, or
a description too long, as Discord's client says it.

## `ProfilePage::change`

What saving would change; none when nothing does.
