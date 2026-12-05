# entry

Desktop entries on Linux: the one that starts SelixyYap at sign-in
(`crate::autostart`), and the one an AppImage installs for itself.

Desktops find a window's icon through the desktop entry its app ID names.
On Wayland that's the only place they look, so without an entry the
taskbar and title bar show a generic icon. A package installs the entry and
the icon; an AppImage installs nothing, so SelixyYap run from one writes both
to the person's data folder before it opens its window, which also puts it
in the app menu. The entry runs the AppImage where it is now, and its
TryExec hides the entry once the AppImage is deleted.

## `ENTRY`

The entry a package installs, whose Exec line names the AppImage instead.

## `appimage`

The AppImage this SelixyYap runs from. An AppImage runs from a temporary
mount, APPDIR, and names its file in APPIMAGE. Programs it starts inherit
both, so they're SelixyYap's only when SelixyYap runs from inside that mount.

## `install`

Puts SelixyYap's entry and icon in the person's data folder when it runs
from an AppImage, unless a package or an AppImage manager already did.

## `install_in`

Writes the entry and icon into `data`, or leaves them: whether it wrote.

## `entry`

The packaged entry, run from `image`.

## `managed`

Whether an AppImage manager, such as Gear Lever or AppImageLauncher, gave
this AppImage an entry of its own, which SelixyYap's would show twice.

## `data_dirs`

`$XDG_DATA_DIRS`, where packages install their entries.

## `xdg_home`

An XDG base folder from its variable, or the one in the home folder.

## `write`

Writes a file whole or not at all: a desktop reading it never sees half.
Readable by all, as a package installs it, not the temporary file's 0600.

## `quoted`

One argument of an entry's Exec line, quoted as the Desktop Entry
specification asks when it holds anything but plain characters.
