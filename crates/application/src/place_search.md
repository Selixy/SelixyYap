# `place_search.rs`

Places to go, searched as Discord's clients search them: where a
message may be forwarded, in the order Discord's Forward To dialog lists
them, and where the quick switcher goes. With nothing searched for,
Forward To lists those chosen, and both then list the conversations
opened lately, then those this account uses most as Discord's clients
count it, fifteen at most, without the message's own conversation or the
one open. A search ranks every place by how well its name matches,
raised by how much it's used, and ties by name. A Matrix message's
Forward To lists its rooms as the sidebar does, those whose name holds
the search.

## `LISTED`

The most places listed before a search.

## `VISITED`

The conversations opened lately that are listed, and that are kept.

## `FOUND`

The most places the quick switcher lists for a search.

## `FREQUENT`

The most used places that count, and the uses of each kept.

## `FREQUENT_EMOJIS`

The emoji Discord's client keeps as frequently used.

## `PlacesUsed::ask`

Asks for Discord's counts once, the first time a Discord message is
forwarded or the quick switcher opens.

## `PlacesUsed::visit`

Counts a conversation opened at `now`: any as opened lately, and a
Discord one for Discord's counts too.

## `PlacesUsed::came`

Takes Discord's counts in place of the old, with this session's uses
added again, as Discord's client does until it saves its own.

## `PlacesUsed::changes`

Counts the changes to what ranks places, so a client can tell when
its list of them is out of date.

## `PlacesUsed::frequent`

The most used places' frecency at `now`, as Discord's client works it
out, by channel id; and the highest.

## `track`

Adds a use of `id` at `at`, keeping the latest [`SAMPLES`].

## `weight`

What a use counts for by its age, as Discord's client weighs it.

## `emoji_weight`

What a use of an emoji counts for by its age: Discord's client weighs
these otherwise than places.

## `frecency`

A place's frecency: its uses in all, scaled by how recent the latest were;
none for a place not used lately.

## `rank_emojis`

`used`'s emoji as Discord's client ranks them, the most used lately first,
and as many as it keeps.

## `name_score`

How well `name` matches `query`, both in lower case, as Discord's search
scores a channel or group: the whole name, its start, within it, each
word within it, its letters in order. A channel's dashes match spaces.

## `person_score`

How well a person's `name` matches `query`, as Discord's search scores
people: by its start, or its letters in order.

## `channel`

The Discord channel a room is.

## `in_order`

`query`'s letters all come in `name`, in order.

## `Place`

A place the quick switcher goes to: a conversation, or a server.

## `Only`

What a search looks for, by the character it starts with.

## `Only::People`

`@`: people.

## `Only::Channels`

`#` in Forward To: channels.

## `Only::Text`

`#` in the quick switcher: text channels.

## `Only::Voice`

`!`: voice channels.

## `Only::Servers`

`*`: servers.

## `Only::of`

What `query` looks for, and the rest of it. Forward To knows `@` and
`#`, and the quick switcher `!` and `*` too, as Discord's do.

## `Ranking`

Ranks places by name and by how much this account uses them.

## `Ranking::frequent`

The most used places' frecency, by Discord id, and the highest.

## `Ranking::server_names`

The servers' names in lower case, by their place in
[`AppState::servers`], made the first time a search needs them.

## `Ranking::boost`

What using the Discord server or channel `id` raises a score by: up
to twice for the most used.

## `Ranking::unsearched`

Those listed with nothing searched for: `first`, then the
conversations opened lately, then those used most.

## `Ranking::room`

How well a conversation matches `query`, in lower case; not at all
if it isn't what the search looks for.

## `Ranking::server`

How well a server matches `query`, in lower case.

## `lower`

`name`'s letters in lower case, for ordering without allocating.

## `found`

The places that matched, the best first, and those as good by `name`
regardless of case.

## `Application::ask_places_used`

Asks for Discord's counts of the places this account uses, the first
time they rank places.

## `AppState::forward_places`

Where the message being forwarded may go, in the order its dialog
lists them.

## `AppState::switcher_places`

Where the quick switcher goes, in the order it lists them: with
nothing searched for, the conversations opened lately but the one
open, then those used most; otherwise the conversations and servers
that match, the best first, up to [`FOUND`]. Conversations this
account may not read stay out, and so do message requests, as the DM
list leaves them out.
