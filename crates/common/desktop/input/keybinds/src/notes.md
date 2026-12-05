# keybinds

Keybinds, as Discord's: keys held together that do something in any app,
such as push to talk or toggling mute. One [`Watcher`] watches them all:
through the GlobalShortcuts portal on Wayland, XInput 2's raw key events on
X11, and low-level keyboard and mouse hooks on Windows. Where none of these
works, they work while SelixyYap's window has the focus, and settings say so.

Holding keybinds (push to talk, push to mute) set
[`selixyyap_core::push_to_talk`]'s atomics from the thread that hears the
key, so the microphone never waits on the window; the others go to the
window's event loop through [`Toggled`].

## `Toggled`

Hears toggling keybinds, from any thread; see [`Action`].

## `Sink`

Does what a keybind says as its keys go down or come up.

## `PAUSED`

While settings record a keybind, keybinds do nothing new.

## `pause`

Keybinds stop and start doing things, as recording starts and stops.
Keybinds held already keep on until their keys come up.

## `Matcher`

Which keybinds hold, from keys going down and up. It allocates only when
made: each event looks through the few keys bound.

## `Matcher::codes`

The scan codes bound, both sides of a modifier in a combination.

## `Matcher::holding`

How many keybinds hold each holding action; see [`Action::hold_slot`].

Some keybind holds.

## `Compiled::keys`

For each key, its index in `codes`, and its other side's for a
modifier in a combination (the same index otherwise).

## `Compiled::fresh`

Completed by the key going down now.

## `Compiled::covers`

Holds every key `other` holds, and more.

## `Matcher::key`

A key went down or came up. A key going down again before coming up
is a repeat and changes nothing. Among the keybinds a key completes,
one that toggles gives way to one that holds all its keys and more,
as Discord's do.

## `Matcher::set`

The desktop says a keybind went down or came up, as the portal does,
having matched its keys itself.

## `Matcher::release_all`

Every key comes up, as when the keys stop coming.

## `Matcher::resync`

Lets go of keys held here that `is_down` says are up, as a key-up
that never came; all but `except`.

## `FOCUSED`

Keybinds from the window's own key events, while nothing else hears
them. The window hands its keys on from the thread its event filter
runs on, so it isn't the window's.

## `FOCUSED_ON`

The window's own key events stand in for global keys.

## `window_key`

The window's own key going down or up, by its scan code, or the focus
going (none), as the window hands them on: runs keybinds while no
global keys work.

## `Watcher`

Watches keybinds in every app it can, until dropped.

## `Watcher::start`

Starts watching `watched`. `toggled` hears toggling keybinds and
`told` where they work whenever that changes, both from any thread.
The window's own key events stand in where nothing else hears keys
(`window_key`).

## `linux::Global`

Global keybinds on Wayland or X11; stop when dropped.

## `linux::Wanted`

A shortcut to bind through the portal: its id, what settings call
it, and the keys SelixyYap would like for it.

## `linux::Global::start`

Wayland's desktops grab keys through the portal; X11 lets any
client hear every key.

## `linux::portal`

Binds the keybinds through the GlobalShortcuts portal and runs them
as the desktop says, until the task is dropped, which ends the
session with the connection.

## `linux::response`

Waits for the portal's answer to a request, at its object path.

## `linux::described`

The shortcuts the desktop bound, in its words.

## `linux::given`

Each shortcut's trigger, in the desktop's words; empty for one it
bound to no keys yet.

## `linux::X11`

XInput 2's raw key events from the root window, which come whatever
window has the focus and leave the key to it. A thread waits on them.

## `linux::tests::wait_held`

Waits up to two seconds for push to talk to be `held` or not.

## `linux::tests::sink`

A sink that keeps the toggles it hears.

## `linux::tests::x11_hears_the_keys_whatever_has_the_focus`

Pressing the keys in another client runs the keybinds. Needs
`DISPLAY` on a private X server, such as `Xvfb :57`, and `xdotool`,
which types through XTEST as a keyboard would.

evdev's V

## `linux::tests::FakePortal`

A stand-in for xdg-desktop-portal's GlobalShortcuts: it answers
each request with Response on the request's path, binds each
shortcut to what was preferred, and then presses the first.

## `linux::tests::the_portal_binds_the_keybinds_and_runs_them`

The portal's handshake, each keybind's shortcut, and push to talk
and a toggle going down and up. Needs a private session bus, as
`dbus-run-session` gives.

## `windows::CHECK_EVERY`

How often a held keybind checks that its keys are still down, in ms.

## `windows::LOGGED`

Key events logged at debug level, to tell why a key isn't heard.

## `windows::Hooked`

The hook thread's keybinds; the hook procedures run on it.

## `windows::Hooked::timer`

The timer checking held keys, while some keybind holds.

## `windows::Hooked::seen`

The virtual key each bound key last went down with, which
Windows keeps the state of.

## `windows::Hooked::virtual_keys`

The virtual keys of the bound keys, to log a key that has one of
them but another scan code.
