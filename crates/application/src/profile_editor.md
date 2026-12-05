# `profile_editor.rs`

The editor of this account's Discord profile, as Discord's client has
it in two places: the main profile, from Edit Profile, with a display
name, pronouns, avatar, bio and a banner colour anyone may set and a
banner that takes Nitro; and the profile in one server, from a server's
"Edit server profile", with a nickname and pronouns anyone may set and
an avatar, banner and bio that take Nitro. See "Editing one's profile"
in docs/discord/people.md.

## `NAME_LIMIT`

The longest name, pronouns and bio Discord takes, in characters: a
server nickname and a display name alike.

## `ProfileText`

A text of the editor's.

## `ProfileText::Name`

The server nickname, or the display name.

## `ProfileText::Colour`

The main profile's banner colour, as `#rrggbb`.

## `ProfileText::ThemeTop`

The main profile's theme colours.

## `PictureEdit`

What becomes of an avatar or banner.

## `PictureEdit::Keep`

It stays as Discord has it.

## `PictureEdit::Reset`

It goes, and the fallback's shows: the main profile's in a server,
Discord's default avatar or none in the main profile.

## `Sent`

What the editor held when it last saved, so that what Discord sends back
afterwards replaces only what wasn't changed since.

## `Sent::saved`

Saving went through; after a failure what Discord sends back is only
what it has, and the editor keeps all that's written.

## `Sent::picture_edits`

[`ProfileEditor::picture_edits`] then.

## `NotAColour`

A banner colour that isn't one, as written.

## `ProfileEditor`

The editor of this account's profile.

## `ProfileEditor::server`

The server's id and name, or none for the main profile.

## `ProfileEditor::profile`

What Discord has; none while it sends it.

## `ProfileEditor::wishlist`

The wishlist its tab shows, asked for when that tab first opens.

## `ProfileEditor::name`

As written, starting from the profile.

## `ProfileEditor::colour`

The banner colour, as `#rrggbb`, or empty for Discord's default.

## `ProfileEditor::theme_top`

The theme colours and name colours as written, the name's font, and
what Discord has of them, taken from the account's profile when it comes.

## `ProfileEditor::chosen_tag`

The server tag chosen: none while it stays as it is, then the server's
id, or none for no tag.

## `ProfileEditor::kept_tag`

The server tag last saved here, which is no longer a change.

## `ProfileEditor::refreshing`

Saved, or failed part way, and waiting for what Discord now has.

## `ProfileEditor::sent`

What the last save sent.

## `ProfileEditor::picture_edits`

How many times a picture was chosen, reset or put back, which says
whether one changed since the save.

## `ProfileEditor::reading`

A picture being read, for the avatar or the banner.

## `ProfileEditor::may_rename`

Whether this account may change its nickname in the server.

## `ProfileEditor::premium`

This account's Nitro, as `premium_type` gives it: 0 for none.

## `ProfileEditor::loading`

Waiting for Discord to send the profile.

## `ProfileEditor::ask_wishlist`

Asks Discord for the wishlist the profile says it has. Without a
profile yet it stays loading, for [`Application::own_profile_loaded`];
a profile without a wishlist has an empty one.

## `ProfileEditor::main`

It edits the main profile, not one server's.

## `ProfileEditor::nitro`

Whether this account has Nitro itself, not Basic or Classic, which a
banner and a server's avatar and bio take: Discord's client checks
`canUsePremiumProfileCustomization`.

## `ProfileEditor::upgrade`

Whether it has a lesser Nitro, which Discord asks it to upgrade.

## `ProfileEditor::animated`

Whether it may set an animated avatar, which Classic may too.

## `ProfileEditor::may_write`

Whether this account may change a text. Discord shows the banner
colour only without Nitro, which sets a banner instead.

## `ProfileEditor::may_picture`

Whether this account may change a picture.

## `ProfileEditor::picture`

The avatar or banner as it would be saved: its address, a new one's
preview, or neither when the fallback's shows.

## `ProfileEditor::resettable`

Whether there's an avatar or banner to reset or remove, as it stands
or as chosen.

## `ProfileEditor::accent`

The banner colour as written: none for Discord's default, and an
error when it isn't a colour.

## `ProfileEditor::theme`

The theme as written: none when both are empty; one colour alone is
used for both.

## `ProfileEditor::name_style`

The name style as chosen: none with no font, effect or colour.

## `ProfileEditor::fill_look`

Takes the theme and name style from the account's profile, once.

## `ProfileEditor::reset_look`

Puts the theme and name style back as Discord has them.
