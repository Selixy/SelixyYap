# `widgets.rs`

The widgets on someone's profile board, as `widgets` in their profile
gives them: `{id, data: {type, ...}}`, the game lists' `data` holding
`games: [{game_id, comment, tags}]`.

## `UNKNOWN_GAME`

What Discord's client calls a game it has no name for.

## `GAMES_AT_ONCE`

How many games Discord's client asks after at once.

## `Widget`

A widget on a board.

## `Widget::title`

Its heading, as Discord's client gives its type.

## `Widget::application`

The application it shows, whose name is its heading.

## `Widget::games`

The games it lists, for a game list.

## `Widget::lists_games`

It's a game list, rather than something else shown only in Discord.

## `WidgetGame`

A game on a widget.

## `WidgetGame::comment`

What they said about it, on a Favorite Game.

## `WidgetGame::name`

Its name, once [`name_games`] has it.

## `WidgetGame::icon`

The address of its picture, once [`name_games`] has it.

## `Game`

A game as `GET /games` describes it.

## `Game::icon`

The address of its icon, else of its cover.

## `parse`

The widgets in a profile. Those of a type Discord's client doesn't know
are left out, as it leaves them out; a game listed twice shows once.

## `parse_games`

The games in an answer from `GET /games?game_ids=...`.

## `hashed`

A picture given as a bare hash on Discord's CDN, as `GET /games` gives
`icon_hash` and `cover_image_hash`.

## `game_picture`

A game's picture, which Discord's client reads as `{type, value}`: the
hash of one on its CDN, or an address.

## `name_games`

Gives the widgets' games the names and pictures in `games`; one that isn't
there stays an unknown game, as in Discord's client.

## `icon_games`

Gives the games still without a picture the icon in an answer from `GET
/applications/public`, which every application has.

## `name_applications`

Heads application widgets with the names in an answer from `GET
/applications/public`.
