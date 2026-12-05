# protocol

Opening Discord's own protocol links in SelixyYap: a current-user
protocol registration on Windows, and the person's default
applications on Linux. SelixyYap's own `selixyyap:` scheme is registered by
its installer or desktop entry; this claims `discord:` only when
Settings says to, and gives the previous handler back when turned off.

The person's own `mimeapps.list` is the setting: it's on while its
default applications name SelixyYap first for `discord:`. SelixyYap's
desktop entry declares only `selixyyap:`, so without a Discord app
installed the desktop doesn't fall back to SelixyYap for Discord's
links; gio and xdg-open follow a default all the same.

## `SUPPORTED`

Whether this platform can claim Discord's protocol links.

## `discord_enabled`

Whether Discord protocol links open in this SelixyYap.

## `set_discord_enabled`

Claims Discord protocol links for this SelixyYap, or gives them back.

## `refresh`

Points a claimed registration at this SelixyYap after its folder moved
or an update replaced it. A handler someone else chose since is left.

## `command`

This SelixyYap as a command: itself, its data folder when it isn't the
usual one, then the link the desktop hands it.

## `windows::register_selixyyap`

Registers SelixyYap's own scheme for this copy, as the installer
does, so a portable copy can be handed `selixyyap:` links too.

## `windows::command_line`

The registered command line, with the link last, after
`--open-link`. Windows puts the link in as it comes, quotes
included, so whatever it splits into follows the marker, where
SelixyYap reads no option. The program comes first, quoted as Windows
names one.

## `windows::is_ours`

Whether a registered command runs a SelixyYap, wherever it lives,
with or without `--open-link`, as earlier builds registered it.

## `windows::set_value`

Writes a string value of `kind`, REG_SZ or REG_EXPAND_SZ.

## `windows::query_string`

A string value under `key`, unexpanded, by its name or the key's
default value when it has none.

## `windows::query_value`

[`query_string`], with the value's type.

## `windows::tests::claims_and_restores_the_discord_protocol`

Writes the current user's registry: run it under Wine with a
throwaway WINEPREFIX, not on a Windows account.

## `linux::SCHEMES`

What the switch claims: Discord's links, and SelixyYap's own, which
another app may have been chosen for.

## `linux::PREVIOUS`

In the data folder: each scheme's line in `mimeapps.list` before
SelixyYap claimed it, as it was, or nothing when there was none.

## `linux::apply`

Claims the schemes in `list`, keeping their lines in `previous`, or
puts those lines back where SelixyYap still has them.

## `linux::names_selixyyap`

Whether a default line names SelixyYap first.

## `linux::key`

The key a `key=value` line sets.

## `linux::defaults`

Where the `[Default Applications]` section's lines start and end.

## `linux::default_line`

`scheme`'s line among the default applications, as it's written.

## `linux::with_line`

A mimeapps.list with `scheme`'s default line set to `line` or taken
out, its other sections and lines as they were.

## `linux::write_list`

Writes the list where it is: through a link, as home-manager or a
dotfiles folder links it from elsewhere, which a new file would cut
off, and keeping its permissions. One that can't be written there
is reported rather than replaced.

## `linux::list`

The person's own default applications.
