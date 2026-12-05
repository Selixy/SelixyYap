# `chat.rs` (14)

## `TagServerAnswer`

What Discord answered for a server tag's card: the server's profile, none
for a server that shows it only to its members, or why it failed.

## `JoinedServer`

A Discord server joined by an invite.

## `JoinedServer::server`

The server, by its server id, and the channel the invite lands in,
by its room id.

## `JoinedServer::form`

Whether the server asks new members to fill in its form, such as
accepting its rules, before they may talk.

## `EventPreview`

What a Discord server's scheduled event shows from its link.

## `EventPreview::event`

The event and its server, by their Discord ids.

## `EventPreview::description`

What the event says about itself, when it says anything.

## `EventPreview::starts_at`

When it starts and ends, in Unix seconds.

## `EventPreview::room`

The channel it happens in, by its room id, or where it happens
when it happens somewhere else.

## `EventPreview::creator`

Who made the event, when Discord says, and how many people are
interested, when it counts them.

## `EventPreview::active`

The event is going on now, or has ended or was canceled.

## `EventPreview::interested`

This account is interested in the event.

## `GiftPreview`

What a Discord gift, such as Nitro, shows before it is redeemed.

## `GiftPreview::name`

What the gift grants, such as "Nitro", and the name of the
subscription plan it grants, when it is one.

## `GiftPreview::gifter`

Who made the gift, by the name Discord shows for them, when it
says.

## `GiftPreview::redeemed`

This account has redeemed the gift already.

## `GiftPreview::spent`

Every use of the gift has been redeemed, by anyone.

## `GiftPreview::in_discord`

Only Discord can redeem the gift: it needs a payment source, or
it's from a promotion. SelixyYap offers its link in the browser.

## `GiftPreview::redeemable`

Whether this account may still redeem the gift here.

## `OAuthGuild`

A server an application could be added to.

## `OAuthGuild::id`

The server, by its Discord id, its name and its icon's address.

## `OAuthGuild::can_add`

This account may add applications to the server.

## `OAuthPreview`

What authorizing a Discord application from its link shows first.

## `OAuthPreview::query`

The link's query, which names the dialog the preview is for.
Authorizing reads the link again, so it sends what this shows.

## `OAuthPreview::name`

The application, what it says about itself, and its icon.

## `OAuthPreview::bot`

The bot the link would add, when it adds one.

## `OAuthPreview::wants`

What each scope it asks for lets it do, in the words of Discord's
authorization page, and a bot's permissions in the server.

## `OAuthPreview::controls_client`

It asks to control the person's Discord client (the `rpc` scope).

## `OAuthPreview::authorized`

This account authorized it for these scopes before.

## `OAuthPreview::redirect`

Where Discord sends the person afterwards, for a sign-in flow.

## `OAuthPreview::guild_install`

It installs to a server, whose picking the link may lock to
`wanted_guild`; the servers it could go to.

## `Interaction`

A use of a bot's control or form, as [`DiscordCommand::Interact`] sends
it; `discord_text` turns it into Discord's body.

## `Interaction::Component`

A button clicked, or options picked in a select menu, under a message.

## `Interaction::guild`

None in a DM.

## `Interaction::application`

The message's `application_id`, or else its author's id, which a
bot's user shares with its app, as Discord's client sends it.

## `Interaction::component_type`

2 for a button, 3 and 5-8 for the select menus.

## `Interaction::values`

The options picked, for a select menu.

## `Interaction::Modal`

A form a bot opened, submitted with what was entered.

## `Interaction::components`

A file upload's `values` are its files' places in `files`, as
`"0"` for the first.

## `Interaction::files`

The files its file uploads carry, which go in the same request.

## `CommandRun`

An app command to run or to complete, with the options entered so far;
`discord_text/interactions.rs` sends it.

## `CommandRun::command`

The command as Discord's index gives it.

## `CommandRun::options`

The options as `/interactions` takes them: `{type, name, value}`
each, a subcommand or group as `{type: 1 or 2, name, options}`. A
file option's `value` is its index in `files` as a string, `"0"`
for the first. For an autocomplete, the option being typed has
`focused: true`.

## `CommandRun::target`

The message or user a context-menu command acts on.
