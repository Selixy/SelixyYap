# `window.rs`

SelixyYap's icon on its window, and its pictures drawn from SVG. Linux
desktops find the icon from the window's app ID, which names the desktop
entry in packaging/linux, which an AppImage installs for itself
(`crate::desktop_entry`); X11 shows the window's own where the entry
isn't installed. Windows shows the executable's icon (build.rs) in
Explorer, and the window loads the same one. Each window toolkit gives
its windows these as it makes them.

## `window_icon`

The window's icon on Linux, at the size packaging/icon.svg is drawn at.

## `RESOURCE`

The icon in packaging/windows/selixyyap.rc.

## `set_on`

Gives a window made without an icon the title bar's small icon and the
taskbar's large one from the executable, each loaded at the size Windows
draws it rather than scaled from one picture.
