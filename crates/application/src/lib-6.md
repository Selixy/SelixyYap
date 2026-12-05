# `lib.rs` (6)

## `AppState::message_link`

A sent Discord message's link, as Copy Message Link copies it, and
its id, as Copy Message ID does; none for any other message.

## `AppState::can_write`

Whether this account's devices can write to the selected room.

## `AppState::writable`

Whether this device can write to a conversation: a Discord channel that
allows it while Discord is connected, or another messenger's open
conversation.

## `AppState::reactable`

What reacting this device may do in a conversation: what a Discord
channel allows while Discord is connected, which a read-only channel
may.

## `AppState::lists_members`

Text channels and group DMs list their members; voice channels and
one-to-one DMs don't.

## `AppState::one_to_one`

The open one-to-one DM, whose other person has a profile.

## `AppState::one_to_one_of`

Whether `room` is a conversation with one other person: a Discord DM
that names them, or a messenger's one-to-one.

## `AppState::dialog_open`

A dialog that takes the keyboard is open, over which the quick
switcher doesn't open and a link handed from outside waits.

## `AppState::HISTORY`

The most places the back arrow remembers.

## `AppState::place`

What the main area shows: a screen of the DM list or Browse Channels
in place of a conversation, or the conversation selected.

## `AppState::place_exists`

Whether a place can be shown again: its conversation is still there,
and its server still offers Browse Channels.

## `AppState::record_visit`

Notes that the place on screen, `previous`, gives way to `next`,
which forgets what going back would have gone forward to.

## `AppState::can_go_back`

Whether the title bar's back arrow has somewhere to go.

## `AppState::can_go_forward`

Whether the title bar's forward arrow has somewhere to go.

## `AppState::hidden_muted`

Whether a muted channel stays out of the list, in a server set to
hide them: the open one stays, and so does one that mentions this
account, whose count the server shows on the rail.

## `AppState::scoped_rooms`

The rooms [`Self::in_scope`], in order, but for the muted channels a
server hides, and the channels it leaves off a list of those this
account follows, with their threads. It finds the server once, so it
suits going through every room, as [`Self::in_scope`] for each
doesn't with many servers.

## `AppState::typing_line`

Who else is typing in the open conversation, as the composer says it; empty
when nobody is.

## `AppState::person`

Someone in the selected room, as far as SelixyYap knows them: listed, found by a
search, holding a role on show, writing lately, or only mentioned.

## `AppState::mention_candidates`

Who and what a message in the selected room may mention: its members, those
found by name and those who wrote lately, then its roles and groups. This
account isn't one of them.

## `AppState::mention_suggestions`

What the word being typed may mean: for `@`, people, best first, then
roles and groups; for `#`, channels.

## `AppState::can_send`

Text, or files to go with it.

## `AppState::drop_refusal`

Why files dropped on the window can't go with the next message, if
they can't.

## `AppState::upload_destination`

Where files dropped on the window go, as Discord's client names it:
`#general`, `@Sam` for a DM, `"Plans"` for a thread, and a group DM
or voice channel by its name alone.

## `AppState::destination`

A conversation's name as Discord's client names it where a message
goes: `#general`, `@Sam` for a DM, `"Plans"` for a thread, and a
group DM or voice channel by its name alone.

## `AppState::can_mark_spoilers`

Whether the next message's files can be marked as spoilers.

## `AppState::can_forward_to`

Whether a message of room `from` can be forwarded into this
conversation from this device: one of the same network that it may
write in, other than a forum, whose posts start with their own title.

## `AppState::relation`

How this Discord account stands with a Discord user.

## `AppState::is_discord_bot`

Whether a Discord user is a bot or an app, as far as it's known.

## `AppState::is_blocked`

Whether this Discord account blocked a Discord user.

## `AppState::dm_that`

The selected conversation, when it's a DM or group DM whose network
lets it do what `can` asks, and not a message request.

## `AppState::search_place`

Where a search from the selected conversation looks: a DM itself,
and a Discord server channel's whole server, as Discord's does.

## `AppState::search_shown`

The search showing beside the selected conversation.
It runs on every frame, so it compares the places without writing
[`Self::search_place`] out.

## `AppState::conversation_that`

The selected conversation, when it shows messages this account may
read, its network lets it do what `can` asks, and it isn't a message
request.

## `AppState::shows_text`

The selected room shows messages: it isn't a voice room, or it's a
voice channel showing its chat.

## `AppState::dm_people`

Who is in the selected DM besides this account, as far as SelixyYap knows:
the other person, or a group's members once they're listed.

## `AppState::group_room`

How many more people the friends picker may choose: a group holds
[`GROUP_LIMIT`].

## `AppState::addable_friends`

The friends the picker offers: those not in the DM already, whose
names start with its query, or a word of them.

## `Relation`

How the linked Discord account stands with someone.

## `Relation::Incoming`

They sent this account a friend request.
