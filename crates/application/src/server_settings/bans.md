# `bans.rs`

Bans: the server's bans, as Discord's client lists them. They're
fetched [`BANS_BATCH`] at a time, in Discord's order, and shown
[`BANS_PER_PAGE`] to a page; a search asks Discord for more by name or
id, and filters those fetched. A ban opens a dialog with its reason and
Revoke Ban, which takes Ban Members.

## `BANS_BATCH`

How many bans Discord sends at a time; a batch this full may have more
after it.

## `BANS_PER_PAGE`

How many bans a page shows.

## `BanInput`

What's done on Bans.

## `BanInput::Query`

The search box's text, as it's typed.

## `BanInput::Search`

Search for it, as Enter and Search do.

## `BanInput::Page`

Go to a page, from 0.

## `BanInput::Open`

Show a ban, by the user's id, or no longer.

## `BanInput::Unban`

Lift the shown ban, as Revoke Ban does.

## `BansPage`

Bans, as far as Discord sent them.

## `BansPage::bans`

In Discord's order: the batches, then what searches found and bans
made since.

## `BansPage::more`

The last batch was full, so Discord may have more, after this
user's id: the last batch's last, not a search's.

## `BansPage::fetching`

Discord is sending a batch or a search's bans.

## `BansPage::page`

The page shown, from 0.

## `BansPage::query`

What the search box has, and the search shown, once asked for.

## `BansPage::open`

The ban shown, by the user's id.

## `BansPage::open_error`

Why Discord didn't lift it.

## `BansPage::shown`

The bans the search shows, or all of them.

## `BansPage::may_have_more`

Whether Discord may have bans past those fetched, which a page
past them asks for; a search doesn't.

## `BansPage::pages`

How many pages there are: one more than those fetched fill when
Discord may have more, as in Discord's client.

## `BansPage::on_page`

The bans on the page shown.

## `BansPage::go`

Goes to a page, giving the user id to fetch the next batch after
when it reaches past those fetched.

## `BansPage::search`

Starts the search typed, giving the text to ask Discord with; a
blank one shows every ban again.

## `BansPage::write`

Takes the search box's text; emptying it shows every ban again, as
in Discord's client.

## `BansPage::take`

Takes a batch, or a search's bans, after those fetched.

## `BansPage::follow`

A ban made or lifted, here or elsewhere.

## `split`

A search's user ids and names, split at commas as Discord's client
splits it: an id is 17 to 19 digits.
