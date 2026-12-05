# direct

## Qui fait quoi

- `build.rs` : les lignes du haut (`TopKind::Friends`, `Nitro`, `Shop`), l'en-tête des messages
  privés, puis les conversations, dans l'ordre de `list_directs`.
- `top.rs` : `TopKind`, l'identifiant d'une entrée du haut, avec son identifiant d'élément,
  son icône et la page Discord qu'elle ouvre dans le navigateur (aucune pour les amis).
- `room.rs` : la ligne d'une conversation, avec son statut et ses activités que `StatusLine` dessine sous le nom.
