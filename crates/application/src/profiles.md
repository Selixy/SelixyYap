# `profiles.rs`

Profile cards, the profile beside a DM, and role cards.

## `Application::show_profile`

Shows someone in the open conversation, or else a Discord friend.

A Discord username comes with the profile; a messenger's
phone number comes with its member.

Discord's roles come with the profile too.

## `Application::show_linked_discord_profile`

Opens a Discord profile named only by its user id, as behind a
`/users/{id}` link. The id stands in as the name until the fetch
fills the card; the open room when it is Discord's is the context
for a server profile, and a DM makes Discord answer with their
main profile when there is no such room.

## `Application::show_friend_profile`

Their DM's profile is their own; elsewhere, the open
server's, as Discord shows someone clicked there.

## `Application::show_role`

Named as the message shows it, until the backend answers.

## `Application::open_profile`

Opens a profile card with what SelixyYap knows, and fetches the rest of a
Discord profile.

## `Application::show_fetched_profile`

Fills in a profile on screen with the rest Discord sent, or says it
didn't, unless it shows the one kept from before.

## `Application::show_kept_profile`

Fills in a profile on screen with the one kept from before, until
Discord's comes.

## `Application::load_own_profile`

Asks for the account's own profile, which its card draws from: the
main one, outside any server.

## `Application::keep_own_profile`

Keeps a profile that's the account's own for its card: the main one.
A server's says when they joined it, and its banner, bio and theme
win over the main profile's, so a card opened in a server is left out.

## `Application::open_profile_tab`

A tab of the full profile opened: it asks Discord once for what it
shows, and only for the full profile, never for a card.

## `Application::ask_open_tabs`

What the full profile's open tabs still want from Discord. A wishlist
that failed is asked for again when the tab or the profile comes back.

## `Application::ask_panel_board`

Asks Discord to name the games of the DM panel's profile, once, when its
board has some: the panel shows them as its game collection.

## `Application::profile_wishlist_loaded`

A wishlist came, for the full profile if it's the one it asked for.

## `Application::show_badge_levels`

Gives the profiles on screen of `user` the levels of their badges, which
come after the rest.

## `Application::show_profile_frame`

Puts the frame the shop described on the profiles of `user` on screen.

## `Application::show_profile_theme`

Gives the profiles on screen of `user` that have no theme the colours of
their avatar.

## `Application::save_note`

Saves this account's note on a Discord user, which the profiles on
screen show at once; Discord keeps no empty notes.

## `Application::loading_profiles`

The profiles on screen of `user` waiting for Discord's.

## `names_games`

Whether a board has games or applications to name.

## `fill_profile`

Puts `profile` on screen in `view`. Presence and activities come from the
member list; the profile doesn't carry them.

## `same_board`

Whether `new` has the board `old` already asked Discord to name.

## `keep_board`

Moves the board `old` asked to name, and its names, to `new`.

## `dm_profile`

What a one-to-one DM knows of its other person's profile.
