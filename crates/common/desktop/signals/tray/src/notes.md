# tray

SelixyYap's icon in the system tray, which keeps SelixyYap running with its window
closed: a StatusNotifierItem on Linux, on the session bus SelixyYap is given,
and a notification-area icon on Windows. Clicking it opens the window; its
menu opens SelixyYap, leaves a call and quits.

## `TOKEN`

The xdg-activation token of the tray click or Open SelixyYap that is
opening the window, which lets a Wayland window come to the front.

## `take_activation_token`

The token of the tray click that asked for the window, once.

## `Choice`

What the tray asks for, or says, handed to the [`Chosen`] the tray was
started with, from the tray's own thread or window procedure: each window
toolkit takes it onto its event loop.

## `Choice::Available`

A tray came or went, which decides what closing the window does.

## `Shown`

What the icon and its menu show.

## `Shown::unread`

A mention or a DM waits unread: the icon has a dot.

## `Shown::call`

In a call: the menu offers Disconnect.

## `Chosen`

Where the tray's choices go. It runs off the window's event loop, so it
only hands the choice on.

## `Tray::start`

Puts SelixyYap's icon in the tray. `chosen` is handed what the person
picked. `None` where there's no tray to use. On Windows it starts on
the window's thread, whose message loop runs the icon's window.

## `Tray::available`

Whether a tray shows the icon now, so the window can close into it.

## `Tray::show`

Shows the unread dot and the call's Disconnect, telling the tray only
when they change.

## `logo`

The Discord logo in blurple, `size` pixels square, with a red dot for
unread messages cut into its corner.

## `linux::SIZES`

The tray's sizes of the icon; the tray scales the nearest.

## `linux::Tray::online`

Registered with a running StatusNotifierWatcher.

## `linux::Item::icons`

The icon without the unread dot, and with it.

## `windows::wide`

A menu text as the null-terminated UTF-16 the menu API takes.

## `windows::ICON_MESSAGE`

The message the icon sends the hidden window with what happened to it.

## `windows::NIN_SELECT`

Keyboard selection, which the shell sends as `NIN_SELECT` and `NIN_KEYSELECT`.

## `windows::ICON`

What the hidden window's procedure needs: the tray runs on the UI
thread, whose message loop winit runs.

## `windows::Icon::added`

The notification area shows it.

## `windows::Icon::icons`

Without the unread dot, and with it.

## `windows::notify`

Tells the notification area about the icon. Not while `ICON` is
borrowed: waiting on Explorer, the thread can run the window procedure.

## `windows::icon`

The logo as an icon with an alpha channel: colour as BGRA, and an empty
mask, which the alpha replaces.

## `windows::menu`

The icon's menu, at the pointer.
