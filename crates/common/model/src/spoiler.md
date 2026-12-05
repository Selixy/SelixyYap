# `spoiler.rs`

Discord's spoilers: text between a pair of `||`, hidden until clicked. Hidden,
a spoiler is a link to `selixyyap:spoiler/{item}/{index}`, which the message text
covers; clicking it reveals that one.

## `HIDDEN`

What a quote or notification shows for a spoiler.

## `link`

The address a message's spoiler at `index` links to while hidden.

## `target`

The message item and spoiler index a clicked link reveals.

## `mark`

Discord Markdown with its spoilers hidden as links, but those `revealed` says
were clicked, which show as written. They count from `first`, for a part of
a message after others with spoilers of their own.

## `hide`

Discord Markdown with each spoiler replaced by [`HIDDEN`], for quotes and
notifications.

## `any`

Whether `markdown` has a spoiler.

## `count`

How many spoilers `markdown` has.

## `spans`

The byte ranges of the spoilers, each with its `||` pair. Pairs inside code
don't count, and neither does an empty pair or one across a paragraph break.

## `find_run`

Where a run of exactly `fence` backticks starts in `text`.

## `plain`

Markdown's text, without its formatting, links or HTML.

## `escape`

`text` with Markdown's punctuation escaped, so it shows as typed.
