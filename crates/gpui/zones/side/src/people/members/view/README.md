# view

## Qui fait quoi

- `members.rs` : `Members`, son état, la préférence qui masque la liste, le profil demandé au cœur.
- `render.rs` : le choix entre la liste, le profil et rien.
- `list.rs` : le texte d'attente ou de vide, et la liste virtualisée.

## Comment

Le cœur envoie les membres à l'ouverture d'un salon. Les images demandées par les lignes arrivent par `Session::sync_later`.
