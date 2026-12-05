# `blocks.rs`

A message's Markdown as Discord's client lays it out in blocks: headings,
subtext, quotes and fenced code apart from the text between them. The
window reads the inline styles in each block's text, so the blocks come
apart before it does.

The rules are Discord's, not CommonMark's. A heading is `#` to `###` and a
space, and subtext `-# `, each on a line of its own. A quote is a run of
`> ` lines, or `>>> ` and the rest of the message, and holds the others but
no quote. Code is fenced by three backticks anywhere, even mid-line, and
one left open is text. Nothing inside a spoiler comes apart, so it stays
hidden whole.

## `Kind::Heading`

`#` to `###`, 1 to 3.

## `Block::quoted`

Inside a quote, behind its bar.

## `Block::runs`

Where its text is in the message, without its markers: one run, or one
a line in a quote of `> ` lines. The runs join with line breaks.

## `Block::text`

Its text: a heading's or subtext's without its marker, code's without
its fences and language.

## `Block::offset`

Where `at`, a byte offset in the message, is in [`Block::text`], when
the `len` bytes from it are all in one of its runs.

## `split`

`markdown`'s blocks in order, or `None` when it's text alone. Text
between blocks keeps its blank lines, less the line break that ends it,
so text of nothing but a line break is an empty line.

## `quote`

A quote's blocks, from its `lines` of `markdown`. An empty quote still
shows, as an empty line.

## `Part::Quote`

A quote's lines, each without its `> `; `>>> ` makes one of the rest.

## `scan`

`text`'s parts, with quotes among them where `quotes` allows.

## `heading`

The heading or subtext on the line at `at`, its content's range without
marker or spaces, and where the next line starts. Spaces may come before
the marker only when `fresh`.

## `quoted`

The quote on the line at `at`: its lines without their `> `, and where it
ends, past the line break after it.

## `code`

Fenced code at `at`: its content's range, without the language or the
line breaks at either end, and where the closing fence ends.

## `fenced`

Code from `start` to the next fence, at least a character of it, less
the line breaks at either end.

## `inline_code`

Past inline code at `at`, or past the backticks there when they don't
open any.
