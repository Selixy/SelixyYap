# `gifs.rs`

The GIF picker, as Discord's client has it beside the emoji: a home of
trending terms, a search, the trending GIFs and the account's favourites.
A click sends a GIF's page as a message; Shift puts it in the composer.
The picker keeps pictures only for the GIFs on screen, or about to be,
and none once it closes. A picture whose tile grows, as the picker widens,
is fetched again larger, the smaller one showing until it comes.

## `GifView`

What the picker shows.

## `GifView::Home`

The Favorites tile, "Trending GIFs" and the trending terms.

## `GifView::Search`

What the search field finds.

## `GifPicture`

A picture the picker shows, by its address.

## `AskedPicture`

A picture the picker shows, and the size it was last asked for at.

## `AskedPicture::outgrown`

Its tile has grown past a tenth over the size it was asked for at, and
the picture filled that: a larger one would be sharper. A picture
smaller than its tile keeps its own size, larger or not.

## `GifPicker::query`

The search field: a search, or in Favorites a filter. It stays as it
was when the picker opens again, as Discord's does.

## `GifPicker::categories`

The home's trending terms, kept once they came, and a GIF for its
"Trending GIFs" tile.

## `GifPicker::results`

The GIFs found: a search's, or those trending.

## `GifPicker::results_for`

What they're for: a search, or `None` for those trending; `None`
outside while nothing was asked.

## `GifPicker::suggestions`

Terms to try instead, for the search shown.

## `GifPicker::favorites_asked`

The favourites were asked for, and those shown are Discord's rather
than those kept on disk.

## `GifPicker::prefetched`

This start asked for what the picker fetches ahead.

## `GifPicker::starred`

Stars used before Discord's favourites came, each adding a GIF or
taking one out: they show at once and reach Discord's once they come,
so a change made elsewhere meanwhile stays.

## `GifPicker::searched`

The search the results are for, once they're a search's.

## `AppState::shown_favorite_gifs`

The favourites the picker lists: the newest first, those whose page
has the filter's letters when there is one, as Discord's client
filters them.

## `AppState::can_pick_gifs`

The GIF picker is offered: in a Discord room this account can write in.

## `Application::prefetch_gifs`

Asks for the favourite GIFs and the picker's home once, at a start, so
their pictures are fetched ahead before the picker is ever opened.
Opening the picker finds both answered, or tries again if one failed.

## `Application::load_favorite_gifs`

Asks for the favourites once, as opening the picker or pointing at a
GIF's star does first.

## `Application::close_gifs`

Closes the picker, letting go of its pictures.

## `Application::search_gifs`

The search field changed, after a pause in typing: search for it,
or in Favorites filter them.

## `Application::show_gifs`

Shows one of the picker's views; the home empties the search.

## `Application::search_gif_category`

A trending term's tile: search for it at once.

## `Application::gifs_shown`

The pictures of the GIFs on screen or about to be, each with the size
to decode it at; the rest are let go. `near_end` says the list is
scrolled near its end, where a search suggests other terms.

## `Application::pick_gif`

A GIF clicked, by its page: sends it as a message on its own, keeping
a reply, or with `insert` puts it in the composer. The picker closes.

## `Application::favorite_gif`

Adds a GIF in the picker to the favourites, by its page, or takes
it out.

## `Application::favorite_message_gif`

The same for a message's GIF, by item and attachment.

## `Application::star_gif`

Adds a GIF to the favourites or takes it out, keeping them all on
Discord; before Discord's have come, once they do.

## `Application::kept_favorite_gifs_came`

Shows the favourites kept on disk, with the stars used since, until
Discord's come.

## `Application::prefetch_favorites`

Fetches ahead what's cheap to keep of Discord's list of favourite GIFs,
on Discord's worker, keeping the cache to the list as it does. Nothing
is held: the files go to the disk, and a tile decodes one when it shows
it. The list kept on disk may be out of date, so it doesn't ask.

## `star`

Adds `gif` to `favorites`, or takes it out; whether that changed them.
