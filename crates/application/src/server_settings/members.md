# `members.rs`

Members, as Discord's server settings list them: the server's members,
newest first or in an order chosen, a page at a time, found by name or
id. Discord sends them in chunks; the page keeps those fetched and asks
for the next once a page goes past them, as Discord's client does.

## `MEMBER_PAGE_SIZES`

The page sizes Members offers, as Discord's footer does.

## `MEMBER_SORTS`

Discord's orders, after its own: by when members joined the server,
newest or oldest first, then by when they joined Discord.

## `MemberInput`

Something done on Members.

## `MemberInput::Search`

Search for this, as typed and settled.

## `MemberInput::Sort`

One of [`MEMBER_SORTS`], from 1.

## `MembersPage`

Members, as fetched so far.

## `MembersPage::members`

Those fetched, in the order chosen.

## `MembersPage::total`

How many match in all, as Discord counts them.

## `MembersPage::more`

The last chunk was full: Discord may have more.

## `MembersPage::after`

The last member of Discord's last chunk, in its order, by when they
joined and their id: where the next chunk starts.

## `MembersPage::text`

The search and order asked for.

## `MembersPage::page`

From 0.

## `MembersPage::asking`

What Discord is asked for.

## `MembersPage::indexing`

Discord is indexing the server first.

## `MembersPage::searched`

Whether a search or an order is chosen, which Discord's client
heads "Search Results".

## `MembersPage::count`

How many members match: Discord's count, or those fetched when it
gives none, or fewer than a chunk.

## `MembersPage::on_page`

The members on the page shown, of those fetched.

## `MembersPage::take`

Discord sent `members` for `query`: the first chunk, or the next.

## `MembersPage::search`

What to ask for to search for `text`, from the start.

## `MembersPage::restart`

A new search: the list empties until Discord answers.

## `MembersPage::again`

The same search again, keeping the page, as after a member's change.

## `MembersPage::go`

Goes to a page; one past those fetched asks for the next chunk.

## `MembersPage::resize`

Shows `size` members a page, keeping the first one shown in view.

## `MembersPage::fetch_for_page`

Asks for the next chunk when the page shown goes past those
fetched.
