# `tray_host.rs`

A stand-in for a desktop's tray, for `scripts/ui-session start --tray`: a
minimal StatusNotifierWatcher on the session's private bus, and commands
that act on the icon registered with it as a tray would.

  tray_host watch           keep a StatusNotifierWatcher running
  tray_host activate        click the icon
  tray_host activate TOKEN [after]
                            click it with an xdg-activation token, sent
                            before the click as KDE Plasma does, or 5 ms
                            after
  tray_host menu            print the menu's visible items
  tray_host click LABEL     choose a menu item
  tray_host icon PATH       save the largest icon as a PAM picture

It runs only on the isolated test display, whose bus is its own: on the
desktop's bus it would stand in for the real tray.

## `linux::Watcher::register_status_notifier_item`

A path names an object of the caller, a bus name one at the usual path.

## `linux::watch`

Forget items whose owner left the bus, as a tray would.

## `linux::item`

The bus name and path of the first icon registered.

## `linux::Layout`

The menu's items as dbusmenu lays them out: id, properties, children.

## `linux::Menu`

The icon's bus name, its menu's path, and the menu's visible items by
id and label; a separator's label is "-".
