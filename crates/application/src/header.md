# `header.rs`

What a conversation's header opens: its pinned messages, a search of a
DM's messages or a whole server's, and the picker that adds friends to a
DM.

## `SEARCH_PAGE`

How many messages a page of search results holds, as Discord sends them.

## `Application::found`

Takes a page of results for the search on screen, if it's the page
it asked for.

## `Application::add_people`

Adds those chosen to the group DM, or with a one-to-one DM, makes a
group of them and its other person, as Discord's client does; the
DM itself stays as it was.

## `Application::group_changed`

A group made opens once the DM list has it.
