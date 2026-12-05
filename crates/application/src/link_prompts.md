# `link_prompts.rs`

What the dialogs a clicked Discord link opens say: a scheduled event's,
a gift's and an application's authorization, each from its dialog's
state ([`EventDialog`], [`GiftDialog`], [`OAuthDialog`]), in Discord's
wording.

## `EventPrompt`

A scheduled event's dialog: when and where it is, what it says, and how
changing interest in it goes.

## `EventPrompt::found`

The event, once found: its name, when it is, and where.

## `EventPrompt::description`

What the event says about itself.

## `EventPrompt::confirm`

What the main button does, such as "Interested"; empty for none.

## `EventPrompt::status`

How it's going, such as "This event is going on now.".

## `GiftPrompt`

A gift's dialog: what it grants, who sent it, and how redeeming goes.

## `GiftPrompt::confirm`

What the main button does, such as "Redeem Gift"; empty for none.

## `GiftPrompt::browser`

The main button opens the gift in the browser, for a gift only
Discord can redeem.

## `OAuthPrompt`

An application's authorization: what it asks for, in words, the
servers it can be added to, and how authorizing goes.

## `OAuthPrompt::detail`

What it says about itself, or the bot it adds.

## `OAuthPrompt::wants`

What it asks for, a line each, and what of that can take over the
account or a server, such as Administrator, in red above it.

## `OAuthPrompt::guilds`

The servers it can be added to, by id and name, and which is
chosen; offered to choose from when `guild_picker`.

## `OAuthPrompt::guild_name`

The one server a link names, which can't be changed.

## `OAuthPrompt::address`

Where Discord sends the person next when SelixyYap won't open it,
such as an app's own address, to copy.

## `OAuthPrompt::confirm`

What the main button does, "Authorize"; empty for none.

## `AppState::event_prompt`

The scheduled event a clicked event link opened, with its times in
the 12-hour clock or not.

## `permission_names`

A bot's asked-for permissions, by the titles of a role's switches,
and how many more it asks for that no switch shows.
