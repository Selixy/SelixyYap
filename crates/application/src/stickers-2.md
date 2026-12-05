# `stickers.rs` (2)

## `Application::sticker_uses`

The stickers this device sent, the most used first, for an adapter to
keep across runs.

## `Application::remember_sticker_uses`

Restores what [`Self::sticker_uses`] kept, keeping any higher count.

## `Application::sticker_favorites`

The stickers this device keeps, for an adapter to keep across runs.

## `Application::remember_sticker_favorites`

Restores what [`Self::sticker_favorites`] kept.

## `room_server`

The server the room `id` names, if it is in one: a DM's room names `@me`
where a server's names its id, and a DM has no server stickers.

## `pictures`

The pictures of a collection's stickers, at the size the picker's tiles
show them.
