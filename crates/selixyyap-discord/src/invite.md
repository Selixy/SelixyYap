# `invite.rs`

Invites to a server: the codes in links people send or paste, what an
invite shows before joining, and what joining by one answers. Discord's
client resolves an invite with `GET /invites/{code}` and joins with
`POST /invites/{code}`; see https://docs.discord.food/resources/invite.

## `INVITE_HOSTS`

The hosts whose `/invite/{code}` links Discord's client takes as
invites, besides discord.gg's `/{code}`.

## `link_code`

The code of an invite link in a message, as Discord's client finds
them: `discord.gg/{code}`, or `/invite/{code}` on discord.com and
discordapp.com, over http or https, with or without `www.`. A query
such as `?event=` is left off, as joining leaves it off.

## `typed_code`

The code in what someone typed or pasted into Join a Server: a link, as
[`link_code`] reads it, or a bare code such as a server's vanity one.
Discord's dialog takes the last part after a `/`.

## `valid`

Discord's invite codes and vanity codes are letters, digits and `-`.

## `Preview`

What an invite shows before joining, from `GET /invites/{code}`.

## `Preview::icon`

The address of the server's icon, if it has one.

## `Preview::channel`

The channel joining lands in, its name and its type.

## `Preview::members`

How many members the server has, and how many are online, when
Discord counts them.

## `Preview::of`

The preview of an invite object; none for one that isn't to a
server's channel, such as a friend or group DM invite, which
SelixyYap doesn't join.

## `Preview::voice`

Whether joining lands in a voice or stage channel.

## `is_voice_channel`

Whether a Discord channel `type` number is a voice or stage channel.

## `Preview::context`

The X-Context-Properties of joining by this invite from `from`, as
Discord's client sends them: where it was joined, and the server
and channel the invite is to.

## `JoinFrom`

Where someone joined a server by an invite.

## `JoinFrom::Dialog`

Join a Server, after typing or pasting the invite.

## `JoinFrom::Link`

The dialog a clicked invite link opens.

## `Joined`

What joining by an invite answered, from `POST /invites/{code}`.

## `Joined::verification_form`

Whether the server asks new members to fill in its form, such as
accepting its rules, before they may talk.
