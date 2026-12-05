# `profile_editor.rs` (2)

## `ProfileEditor::too_long`

A text that's longer than Discord takes.

## `ProfileEditor::change`

What saving would change; none when nothing does.

## `parse_colour`

A colour as written, as `#rgb` or `#rrggbb`: none when empty.
A colour as written, `#rrggbb`, `#rgb` or either without the `#`;
none for nothing written.

## `colour_text`

A colour as the editor writes it.

## `Application::edit_profile`

Opens the editor of this account's main profile, as Edit Profile
does, and asks Discord for it.

## `Application::edit_server_profile`

Opens the editor of this account's profile in a Discord server, by
its server id or one of its channels' room ids, and asks Discord for
the profile.

## `Application::premium_type`

This account's Nitro, as `premium_type` gives it: 0 for none.

## `Application::open_wishlist`

Opens the editor's wishlist tab: asks Discord the first time, and again
after a failure. While the profile is still on its way, that waits for
it, which says where the wishlist is.

## `Application::choose_name_style`

Sets the name style its window chose; Discord's usual font with its
usual white is no style at all. Colours are hex, joined by commas.

## `Application::choose_server_tag`

Picks the server whose tag to wear; an empty id for no tag.

## `Application::pick_profile_picture`

Reads a picture chosen for the avatar or banner.

## `Application::reset_profile_picture`

Goes back to the fallback's avatar or banner, as Discord's Reset
Avatar in a server and Remove Avatar in the main profile do.

## `Application::undo_profile_edits`

Puts back what Discord has, dropping a picture being read.

## `Application::unlock_nitro`

Opens Discord's Nitro page, from the editor's offer.
