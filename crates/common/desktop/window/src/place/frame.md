# `frame.rs`

Where the window's frame is on the desktop, and putting the next window
there, on Windows, which tells where the monitors are.

## `TITLE_BAR`

How much of the frame's top must show on a monitor to keep the window
where it was: about the title bar, by which it's moved.

## `monitor_info`

What a monitor says of itself: its whole rectangle, and the work area
the taskbar leaves.

## `frame`

The window's frame, in the desktop's pixels.

## `read`

The frame's top left corner while the window is neither maximized,
minimized, when Windows puts it far off screen, nor full screen, when
it covers its monitor.

## `put`

Puts a window not yet shown at `at`, unless its title bar would show on
no monitor there, as after one was unplugged: it stays where Windows
made it then. Either way it's shrunk to the work area of the monitor
it's on if it no longer fits there.
