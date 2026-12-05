# `keybinds.rs`

Keybinds' keys and what they do, as the window keeps, shows and records
them: a [`Shortcut`] of up to [`MOST_KEYS`] keys, the [`Action`] it
does, the [`Binding`]s `layout.json` keeps, the [`Recorder`] that takes
a new one from the keys pressed, and the [`Status`] of where they work.
The root crate's watcher watches them in every app.

## `MOST_KEYS`

The most keys one keybind holds together.

## `MOUSE_4`

Mouse buttons share the saved scan-code field, tagged above Windows' 16-bit
scan codes so keyboard bindings keep their meaning.

## `MODIFIERS`

Ctrl, Shift, Alt and Super: each side's scan code, as winit gives them,
and the XDG shortcuts specification's name for it. In a combination
either side holds it.

## `modifier`

The modifier `code` is a side of, if it's one.

## `Key`

A key recorded in settings.

## `Key::scancode`

winit's scan code for it: evdev's on Linux, which X11 reports 8
higher, and set 1's on Windows, with 0xE000 for an extended key.

## `Key::name`

As settings show it, such as "V" or "Right Ctrl".

## `Key::trigger`

Its XKB keysym name, such as "v" or "Control_R", from which the
GlobalShortcuts portal gets the shortcut SelixyYap would like.

## `Shortcut`

The keys of a keybind, held together: one to [`MOST_KEYS`], modifiers
first.

Saved as the last key, with the others before it in `with`. A single key
is saved as before keybinds had more, and a build from then reads a
combination as its last key rather than failing on the file.

## `Shortcut::new`

These keys held together, each once, modifiers first; none for none.

## `Shortcut::name`

As settings show it, such as "Ctrl + Shift + M": in a combination a
modifier goes without its side, as either side holds it.

## `Shortcut::trigger`

The shortcut to offer the portal in the XDG shortcuts specification's
words, such as "CTRL+SHIFT+m": modifiers and then one other key. None
when the keys can't be put that way.

## `Action`

What a keybind does, as Discord's actions.

## `Action::ToggleVoiceMode`

Switches between push to talk and voice activity.

## `Action::Unassigned`

Does nothing, as a keybind just added; an action from a later
build reads as this, so it's last.

## `Action::OFFERED`

The actions settings offer, in Discord's order.

## `Action::label`

Its name, as Discord's settings give it; the portal shows it.

## `Action::description`

What it does, as Discord's settings say under it.

## `Action::holds`

It lasts while its keys are held, rather than happening once a press.

## `Action::hold_slot`

Its place among those that hold.

## `Binding`

A keybind in settings, as `layout.json` keeps them.

## `Binding::id`

Its own number, which the desktop's shortcut for it is named after,
so the desktop keeps what it allowed when others go.

## `Binding::keys`

None until recorded.

## `Binding::enabled`

Off, it keeps its action and keys but isn't watched.

## `Binding::shortcut_id`

Its shortcut's name for the portal.

## `Watched`

A keybind to watch.

## `Watched::id`

The portal's name for it, which stays the same from run to run.

## `TALK_SHORTCUT`

The shortcut id of the Voice page's push-to-talk key, as before there
were other keybinds, so the desktop keeps what it allowed for it.

## `Recorder`

Records a keybind from the keys pressed while settings record one: each
key pressed joins it, and it's done once they're all up again.

## `Recorder::down`

Keys down now, of those pressed since recording began.

## `Recorder::key`

A key went down or up; the keybind once every key is up again.

## `Recorder::shown`

The keys so far, as settings show them while recording.

## `Recorder::finish`

The keys pressed so far, as when the window loses the focus while
they're held; none if none were.

## `Reach`

Where keybinds work.

## `Reach::Asking`

Asking the desktop for them.

## `Reach::Everywhere`

In every app, as SelixyYap hears every key.

## `Reach::Desktop`

In every app, as the desktop runs them: it may give them other keys,
or none until it's asked to allow them; see [`Status::given`].

## `Reach::Focused`

Only while SelixyYap's window has the focus, for this reason, which
the note goes on from.

## `Status`

Where keybinds work, and what the desktop gave each.

## `Status::given`

Each keybind's shortcut in the desktop's words, by its id, while the
desktop runs them; empty for one it hasn't allowed yet.

## `Status::talk_note`

What the Voice page says under the push-to-talk key.

## `Status::page_note`

What the Keybinds page says above the keybinds.
