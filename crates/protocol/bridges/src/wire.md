# `wire.rs`

The sidecar's JSON lines (`docs/protocol.md` of selixyyap-bridges).

## `Line`

One line from the sidecar: a reply (`id`) or an event (`event`).

## `Chat::members`

How many people are in it, when the connector knows; 0 when not.

## `Chat::last_message`

Unix seconds.

## `Chat::trusted`

The connector trusts it: a contact's, or a group joined a while ago.

## `Chat::mentions`

How many unread messages mention this account, when the connector
knows; 0 when not.

## `Chat::community`

The conversation is a community itself, no room.

## `Chat::parent`

The community a group belongs to, by conversation id.

## `Chat::announcement`

The community's announcement group.

## `Chat::read_only`

This account may not send here.

## `Chat::position`

The order the messenger gives a community's groups.

## `Attachment::id`

What `media.download` takes to fetch the file.

## `Attachment::thumb`

A small picture kept in the message itself, as a `data:` address,
or a link: it shows before anything is downloaded.

## `Contact`

A person seen in the messages: the sidecar's `contact.upsert`.

## `Contact::id`

The `sender` of their messages.

## `Message::mentions_me`

It mentions this account, or answers one of its messages.

## `Message::reply_to`

The message this one answers.

## `Message::mentions`

The people the text names, as `@name`.

## `Message::time`

Unix seconds.

## `Message::delivered`

Who has it, and who has read it, as the receipts the messenger sent
said, kept by the sidecar across restarts.

## `Mention`

Someone a message's text names with `@name`.

## `Member`

Someone in a conversation: the sidecar's `chat.members` answer.

## `Member::id`

The `sender` of their messages.

## `Member::handle`

What names them besides the name: a number, a username.

## `Member::admin`

`admin`, `creator`, or empty.

## `PersonInfo`

What the messenger says of one person: the sidecar's `person.info`
answer. Each field is empty or absent when the messenger gave nothing.

## `PersonInfo::last_seen`

Unix seconds; 0 when unknown.
