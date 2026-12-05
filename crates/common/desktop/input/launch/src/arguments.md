# `arguments.rs`

## `flag_argument`

Whether `flag` was given, taking it out of `arguments`.

## `OPEN_LINK`

Comes before the link a desktop hands SelixyYap, as its registrations
write it: `selixyyap --open-link LINK`.

## `handed_link`

The link after `--open-link`, taking both, and anything after them, out
of `arguments`. Windows writes a link into the registered command line
as it comes, so one holding a quote splits into more arguments there:
none of them is ever read as an option, and with more than one the link
goes too, `Err` holding how many were refused. Without a link, as a
desktop entry's `%u` is when the menu starts it, there's none.

## `link_arguments`

Links given as arguments, taking them out of `arguments`: anything
under `discord:` or `selixyyap:`, whether or not SelixyYap has a place for
it, and Discord's web links that it has.
