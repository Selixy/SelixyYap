# `lib.rs` (9)

## `Action::BrowseChannels`

Show Browse Channels for the Discord server navigated to in place
of its conversation.

## `Action::BrowseFollow`

Tick a channel's box in Browse Channels, by its room id, or a
category's switch, or clear it with `follow` false.

## `Action::MessagePerson`

Open the DM with someone, by Discord user id, starting one with a
Discord friend if there's none.

## `Action::MessageFromProfile`

Send someone a message from their profile card, in their DM, which
opens, or starts as [`Action::MessagePerson`] starts one.

## `Action::ShowProfilePanel`

Show or hide the other person's profile beside a one-to-one DM.

## `Action::RemoveFriendRequest`

Ignore a Discord user's friend request, or cancel this account's.

## `Action::Pin`

Pin a DM to the top of the DM list, or unpin it.

## `Action::SetPinned`

The DMs pinned on this device, as it remembers them.

## `Action::Archive`

Archive a server, a channel or a DM, or bring it back.

## `Action::SetArchived`

What this device archived, as it remembers it.

## `Action::SetArchiveFolder`

The archive folder's id, as this device remembers it.

## `Action::OpenArchives`

The Archives screen, in place of a conversation.

## `Action::SetGroupLayout`

Where the rail puts the large messenger groups and how each
notifies, as this device remembers them.

## `Action::MovePinned`

Drag a pinned DM onto another pinned one: it takes that one's place,
the others shifting along.

## `Action::CloseDm`

Close a Discord DM; it comes back when either side writes.

## `Action::ShowPins`

Show the selected DM's pinned messages, or stop.

## `Action::HoverReaction`

The pointer went over a message's reaction, by item and key, or left
it.

## `Action::OpenGifs`

Open the GIF picker, or close it.

## `Action::SearchGifs`

The GIF picker's search field, after a pause in typing.

## `Action::ShowGifs`

Show one of the GIF picker's views.

## `Action::SearchGifCategory`

Search for a trending term from the GIF picker's home.

## `Action::GifsShown`

The pictures of the GIFs on screen or about to be, with the size to
decode each at, and whether the list is scrolled near its end.

## `Action::PickGif`

Send a GIF, by its page, or with `insert` put it in the composer.

## `Action::FavoriteGif`

Add a GIF to the favourites, by its page, or take it out.

## `Action::FavoriteMessageGif`

The same for a message's GIF, by item and attachment.

## `Action::LoadFavoriteGifs`

Load the favourite GIFs, if they haven't, as a star is about to be
used.

## `Action::OpenStickers`

Open the sticker picker, or close it.

## `Action::StickersShown`

The pictures of the picker's tiles in sight, by their addresses.

## `Action::SearchStickers`

The sticker picker's search field: the stickers whose names hold it.

## `Action::PickSticker`

Send a sticker, by its id, as a message of its own.

## `Action::FavoriteEmoji`

Star an emoji among the Discord account's favourites, or let it go, by
the name Discord's settings keep it by: a custom emoji's id, or a
Unicode emoji's Discord name.

## `Action::WantedPictures`

Pictures the picker draws that are not on screen, by address, which it
shows once they come.

## `Action::FavoriteSticker`

Keep a sticker among the favorites, or let it go, by its id.

## `Action::ShowReactions`

Open a message's Reactions window, by item, on the reaction `key`,
or the one most reacted with.

## `Action::ShowReactors`

Show who reacted with another of the window's reactions.

## `Action::MoreReactors`

Load the window's next page of people.

## `Action::RemoveReactor`

Remove someone's reaction in the window, by user id: this
account's, or as a moderator anyone's.

## `Action::ShowThreads`

Show the open Discord channel's list of its threads, or close it.

## `Action::SearchThreads`

Search the list's threads by name; an empty query shows the list.

## `Action::MoreThreads`

Load the list's next page of archived threads.

## `Action::SearchPosts`

Search the forum's posts by title; an empty query shows them all.

## `Action::SortPosts`

Order the forum's posts by when they were made (`Some(true)`), by their
latest message (`Some(false)`), or as the forum itself sorts them (`None`).

## `Action::MorePosts`

The forum's list of posts scrolled near its end: load more of them.

## `Action::NewPost`

Open the form for a post in the forum on screen.

## `Action::WriteNewPost`

Write the form's title or message.

## `Action::TogglePostTag`

Give the post a tag, by id, or take it away.
