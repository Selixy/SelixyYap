# activate

## Qui fait quoi

- `wayland.rs` : `activate`, sous Linux.

## Notes des fichiers

### `wayland.rs`

#### `activate`

Brings a shown window forward with the token a later start brought, on
Wayland, where the window's toolkit can't give one to a window it already
made.

The `unsafe` calls take the display and surface pointers of a live window,
borrowed for the call.
