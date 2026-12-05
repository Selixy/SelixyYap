# `new_post.rs`

Posting in a Discord forum, as the form at the top of Discord's forum
does: a title, up to five of the forum's tags, and a first message of
text, files or both. The form keeps what was written while other rooms
show, and shows again with its forum; the files are the forum's staged
ones. Once Discord makes the post, it opens beside the forum.

## `POST_TITLE_LIMIT`

The longest title a post may have, in characters, as Discord's client
allows.

## `POST_TAGS`

The most tags a post may have.

## `NewPost`

The form for a post in a forum.

## `NewPost::room`

The forum's room id.

## `NewPost::tags`

The tags chosen, by id, in the order they were.

## `NewPost::leaving`

Closing it asks first, as something was written.

## `NewPost::sent`

The files that went with the post, which leave the form once made.

## `AppState::new_post`

The form for a post in the forum on screen, while it's open.

## `Application::can_post`

Whether this account may post in the forum on screen, as Discord's
client decides: with Send Messages there, while Discord is connected.

## `Application::post_tags`

The tags a post in a forum, by room id, may take, in its order: the
moderated ones only with Manage Threads.

## `Application::open_new_post`

Opens the form at the top of the forum on screen, as its New Post
button does, with what was written there before.

## `Application::write_new_post`

Writes the form's title, as a single line of at most
[`POST_TITLE_LIMIT`] characters, or its message.

## `Application::toggle_post_tag`

Gives the post a tag, by id, or takes it away; at most
[`POST_TAGS`], of those it may take.

## `Application::create_post`

Makes the post the form describes, as its Post button does, unless
it lacks a title, a message, or a tag the forum requires.

## `Application::close_new_post`

Closes the form, as its close button does, asking first when
something was written in it; with `sure`, closes it anyway, and its
files go.

## `Application::forum_posted`

The post was made: it opens beside its forum, now if it lists, as
Discord tells of it before answering, else once it does.
