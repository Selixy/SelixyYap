# autostart

Starting SelixyYap when the person signs in to their computer: a value in the
registry's Run key on Windows, an XDG autostart entry on Linux. The entry is
the setting, so one turned off in Task Manager, or a deleted file, shows as
off in Settings too. It starts SelixyYap with `--background`, in the tray.

## `SUPPORTED`

Whether this platform can start SelixyYap at sign-in.

## `NAME`

The name the entry goes by: the Run key's value, and the Inno Setup
installer's, which writes the same one.

## `enabled`

Whether SelixyYap starts when the person signs in.

## `set`

Starts SelixyYap at sign-in, or stops it.

## `refresh`

Points an entry at this SelixyYap, after its folder moved or an update.

## `command`

What starts SelixyYap in the tray, with the data folder this one uses.

## `windows_argument`

One argument of the command line, quoted when it holds a space, as
Windows splits a command line into arguments.

## `windows_program`

The program a command line runs, always quoted as Windows registers one:
a protocol handler's, and the `Run` key's, name it that way whatever the
path holds, so a path that later gains a space still runs that program
rather than a longer name of its own.

## `windows_quoted`

`argument` quoted and escaped as Windows splits a command line.

## `linux::config`

`$XDG_CONFIG_HOME`, or `~/.config`.

## `linux::entry_enabled`

The entry is there and not turned off, as desktops turn one off
without deleting it.

## `windows::APPROVED`

Where Task Manager's Startup apps page keeps an entry turned off.

## `windows::query`

The entry's value under `key`, if it has one of the `kind` asked for.

## `windows::tests`

Writes the current user's registry: run it under Wine with a
throwaway WINEPREFIX, not on a Windows account.
