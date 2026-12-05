# queue

Les liens confiés à l'instance ouverte sous Windows, dont l'évènement nommé ne porte aucun mot. Compilé aussi pour les tests.

## Qui fait quoi

- `links.rs` : `queue_link`, `drain_link_queue` et `clear_link_queue`.
- `tests.rs` : les tests.

## Notes des fichiers

### `links.rs`

#### `LINK_QUEUE`

The folder under a data folder holding links handed to its running
SelixyYap on Windows.

#### `queue_link`

Leaves a link for the running SelixyYap on `root` to take when its event
is set. The file lands whole under its final name, so the running one
never reads a half-written link.

#### `drain_link_queue`

Takes the links waiting on `root`, oldest first.

#### `clear_link_queue`

Drops links left for a SelixyYap that has gone; the new first start on a
folder opens no stale link when a later start shows its window.
