# keys

## Qui fait quoi

- `scancode.rs` : `scancode_named`, le code de touche de la plateforme (evdev sous Linux, scan code
  sous Windows) pour le nom d'une touche physique (`KeyA`, `ControlLeft`), nommée comme winit le
  fait.
- `naming.rs` : `key_name`, le nom montré d'une touche, et `trigger`, son nom pour le portail
  (Linux), à partir de `Pressed` et `Side`, de la fenêtre GPUI.

## Utilisation

La fenêtre convertit son événement clavier en `Pressed` (nom de touche nommée comme le
`Debug` de `winit::keyboard::NamedKey`) et en `Side`, puis construit la `Key` enregistrée.
