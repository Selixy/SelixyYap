# `directory.rs`

Who is in a conversation, and what the messenger says of one person: the
sidecar's `chat.members` and `person.info`, shown as the member list and
the card beside a one-to-one conversation.

## `Listed`

The conversation whose members are listed, as the sidecar named them.

## `Bridges::ask_members`

Asks who is in a conversation; the list or an error always comes.

## `Bridges::show_members`

The list again, with the names and pictures learned since.

## `Bridges::member_learned`

Someone's name or picture arrived: the list shows it if they are in it.

## `Bridges::directory_dropped`

The sidecar stopped: what was asked will not be answered.
