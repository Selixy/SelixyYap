# `forum.rs`

A Discord forum, which shows its posts in place of messages, as Discord's
client shows one: its active posts, pinned ones first, then its older,
archived ones a page at a time, or the posts a search of their titles
finds. Each post shows as a card with its first message. The active posts
are the server's, as its snapshot shares them; their first messages are
asked for ten at a time, for the cards near the top and then for more as
the list scrolls, as Discord's client asks for those it shows. Archived
pages and a search's results bring their own. All of it is kept only
while the forum shows.

## `CARDS`

How many cards want their first messages at first, and how many more
each time the list scrolls near its end: a page.

## `STARTERS_PER_ASK`

How many posts' first messages one request asks for, as Discord's client
asks for them.

## `ForumView`

The forum on screen.

## `ForumView::by_creation`

The order the viewer chose, which the forum's own sort gives way to.

## `ForumView::list`

Its archived posts and a search, as a channel's list of threads keeps
them.

## `ForumView::starters`

Posts' first messages, by room id; none where it was deleted.

## `ForumView::asking`

Posts whose first messages are on their way.

## `ForumView::stalled`

Asking failed: it waits for the list to scroll before asking again.

## `ForumView::shown`

How many cards, from the top, want their first messages.

## `ForumView::read`

The last message read here when it opened, a snowflake: posts made
after it, which this account never opened, are new.

## `ForumPosts`

A forum's posts as it shows them.

## `ForumPosts::active`

Its active posts, pinned ones first, then by their latest message,
or by when they were made, as the forum sorts them.

## `ForumPosts::older`

Older, archived ones, by their latest message.

## `ForumPosts::found`

What a search of their titles found, while one shows: `None` while
it's on its way, or why it failed.

## `ForumPost`

A post as its card shows it.

## `ForumPost::tags`

Its tags, in the forum's order.

## `ForumPost::starter`

Its first message: `None` until it comes, `Some(None)` when it was
deleted.

## `ForumPost::new`

Made since the forum was last read, and never opened.

## `ForumInfo`

What a forum says of its posts, besides them.

## `ForumInfo::require_tag`

A post must take one of its tags.

## `ForumInfo::reaction`

The emoji a post without reactions offers.

## `ForumView::loading`

A page of posts, or first messages, is on its way.

## `ForumView::wants_more`

Scrolling further wants more: of `cards`, some beyond those that
have asked for their first messages, or older posts still to load.

## `AppState::forum`

The Discord forum on screen.

## `Application::show_forum`

Shows a forum, by room id, in place of messages: its posts, and the
first messages of those on top. Discord sends its active posts, and
any made while it shows, with the server's threads.

## `Application::close_forum`

Forgets the forum, as another room shows.

## `Application::search_posts`

Searches the posts' titles, as Enter in the forum's search does; an
empty query shows the posts again.

## `Application::more_posts`

Wants another page of cards, as the list does when scrolled near its
end: their first messages, and older posts once the active ones run
out.

## `Application::forum_page_came`

Takes a page of posts for the forum, if it's the one it asked for,
with their first messages.

## `Application::posts_came`

Takes first messages for the forum's cards, and asks for the next
ones they want.

## `Application::ask_starters`

Asks for the first messages the cards on top want, unless some are
on their way: the posts the server's snapshot knows, as archived
pages and searches bring their own.

## `Application::forum_posts`

The forum's posts as it shows them, while one shows.

## `Application::forum_info`

What the forum, by room id, says of its posts.

## `Application::forum_read`

The last message read in a forum, by room id, as a snowflake.

## `created`

When a post was made, as a snowflake: its room id's.
