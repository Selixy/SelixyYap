# keybinds (suite)

## `windows::Hook`

Low-level keyboard and mouse hooks on a thread of their own, which see
every input event, releases included, and pass each on. Removed when
dropped.

## `windows::code`

The key as winit names it, which is how settings recorded it: a scan
code of 0, as keyboard software and remappers send, comes from the
virtual key in the focused window's layout, and the code goes
through winit's own mapping, as the window's key events do. None for
a key Windows makes up, such as the Left Ctrl that AltGr sends.

## `windows::key_down`

Whether Windows has `code` down now, by the virtual key it last went
down with; true for a key that never did, which can't be told.

## `windows::event`

A bound key went down or came up, on the hook thread, with the
virtual key Windows sent for it.

## `windows::timing`

Checks the timer runs while some keybind holds, and only then.

## `windows::check_held`

Lets a held keybind go once Windows says its key is up, as when the
key-up went to the secure desktop or a program run as administrator.

## `windows::log`

Logs a few key events at debug level that might be a bound key: a
scan code of 0, or a bound key's virtual key with another scan code.
Keys bound to nothing else go unlogged.

## `windows::proc`

Notes bound keys going down or up, and passes every key on.

## `windows::mouse_proc`

Notes bound side buttons going down or up, and passes every mouse
event on. XBUTTON1 is Mouse 4 (Back); XBUTTON2 is Mouse 5 (Forward).

## `windows::hooked_here`

Only for the tests, which run the hook procedures on their own
thread.

## `windows::tests::TALK_STATE`

The hook tests share the microphone's held state.

## `windows::tests::send`

Types a key by its scan code, as a keyboard would.

## `windows::tests::send_mouse`

Clicks a side button, as a mouse would.

## `windows::tests::key`

Hands the keyboard hook a key, as Windows would.

## `windows::tests::a_key_without_a_scan_code_is_known_by_its_virtual_key`

A key with a scan code of 0, as keyboard software sends, is the
key its virtual key names; issues #78 and #182.

V

VK_V

## `windows::tests::an_extended_key_is_its_own`

Right Ctrl

## `windows::tests::the_installed_mouse_hook_hears_mouse_4_go_down_and_up`

The installed mouse hook hears Mouse 4 anywhere, down and up. Run it
alone, on a desktop, or under Wine with an X server.

## `windows::tests::the_hook_hears_the_keys_go_down_and_up`

The hook hears the keys typed anywhere, down and up, and a
combination toggles once. Run it alone, on a desktop, or under
Wine with an X server.

V

Ctrl+M

B

a repeat

## `tests::run`

Runs `events` (code, down) through keybinds and returns what they did.

## `tests::a_combination_needs_its_keys_held_together_and_either_ctrl`

A key alone is its side only.
