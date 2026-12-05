# unix

L'écoute par une socket Unix, `instance.socket` dans le dossier de données, en `0600` dès sa création.

## Qui fait quoi

- `line.rs` : la ligne échangée et `ask`.
- `listener.rs` : `Listener`.
- `tests.rs` : les tests.

## Notes des fichiers

### `line.rs`

#### `launch_line`

A later start as one socket line: `open`, then its token and link,
with `-` for either it hasn't got. Neither has whitespace.

#### `launch_from_line`

Reads a socket line back, including the older `open [token]` shape.
