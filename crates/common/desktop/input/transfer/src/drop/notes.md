# drop

Files dragged onto the window from a file manager. winit reports them on
X11 and Windows; on Wayland, where winit has no drag and drop, a data
device of SelixyYap's own on winit's connection does.

A `wl_data_device` for the seat, on winit's `wl_display` but on a
queue of its own, which a thread dispatches: winit reads the socket
and libwayland queues these events for the thread. It takes
`text/uri-list` on a drop. There's a device for each seat, not for a
window, so a window made again needs nothing new.

## `Drag`

A drag of files over the window.

## `Drag::Entered`

Files came over the window.

## `Drag::Moved`

The pointer dragging them is here, in the window's logical pixels as
the platform has them, before SelixyYap's zoom.

## `Drag::Left`

They left it, or the drag ended elsewhere.

## `Drag::Dropped`

They were let go over it.

## `Pointer`

Where the pointer is over a window, for the drags winit reports without
it: on X11 and Windows. One is made for each drag and asked while the
files hover.

## `Pointer::scale`

The window's scale, from its physical pixels to its logical ones.

## `Source::X11`

A connection of its own, and the window.

## `Pointer::of`

For `window`, whose physical pixels are `scale` of its logical ones.

## `Pointer::at`

Where it is now, unless the platform won't say.

## `wayland::watch`

Watches for files dragged over SelixyYap's windows on the connection whose
`wl_display` this is, reporting each step to `report` from a thread.

##### Safety

`display` is a live `wl_display`, which stays connected while the
process runs, as winit's does for its event loop's life.

## `wayland::State::seats`

Seats announced before the manager, waiting for it.

## `wayland::State::offer`

The offer over a window, and whether it holds files.

## `wayland::State::left`

The offer a drag left with, kept until the next drag comes: Weston
cancels a drag whose last offer is destroyed before another
client's takes its place.

## `wayland::Offered`

Whether an offer holds files.

## `wayland::State::receive`

The files a dropped offer lists. The source writes them to a pipe,
read here as the source sends them.
