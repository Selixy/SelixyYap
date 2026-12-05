# `arrange.rs`

Dragging a Discord server's channels and categories in its channel list.

## `SHOWN`

The channel list as it shows, by room id: #rules outside any category,
Talk with #general, #news and Lounge, Games with #chess and Arena, and
Empty, which locks @everyone out of sending.

## `server`

The server with `me` in it, holding `roles`; user 1 owns it.

## `landing`

Where the row `dragged` lands dropped on the row `onto`.

## `moved`

What dropping the row `dragged` on the row `onto` asks Discord for,
keeping a channel's permissions if asked: each channel's or category's
id, position, and new category's id.
