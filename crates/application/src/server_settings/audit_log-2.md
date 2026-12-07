# `audit_log.rs` (2)

## `kind`

What an action did, as Discord's client colours it.

## `Target`

What kind of thing an action is done to.

## `deleted_name`

The name a deleting entry gives what it deleted, `#name` for a
channel that held messages.

## `shown`

A value as a template shows it.

## `iso_seconds`

An ISO time as Unix seconds.

## `plural`

`one` for one, else `other`, with `#` for the number, as Discord's
plurals.

## `permission_names`

The names of the permissions in `bits`, in Discord's order: a channel's
say "Manage Channel" and "View Channel".

## `line`

A line without items.

## `Render`

Words a page's rows.

## `Render::row`

AutoMod's rows show its avatar in Discord's client, not the
user's; SelixyYap has none to show.

## `Render::target`

What an entry was done to, as Discord's client names it.

## `Render::channel`

A channel an entry's options name.

## `Render::names`

The names an entry's title sets in bold, resolved for `audit_title::title`
(which writes the sentence, see `audit_title/README.md`).

## `Render::lines`

The lines an entry's arrow opens, numbered as they show.

## `Render::value`

A value as Discord's log shows it for its key.

## `Render::change`

The lines one change gives, in Discord's words for its target.

## `Render::subtarget`

Who a channel's permission override is for: a member's name, or a
role's.

## `Render::command_permission`

An app command's permission for a role, member or channel.

## `Render::template`

The line for a change, as Discord's templates for its target word
it; none for a change they don't show.

## `privacy`

A stage's or event's privacy, as Discord words it.

## `tag_change`

A forum's change of tags, as Discord's log words the first: one added,
else one removed, else one renamed.

## `hidden`

Keys a target's lines leave out, as Discord's client does.
