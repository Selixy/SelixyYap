# fields

Les champs de texte, créés et suivis selon ce que la page ouverte demande.

## Qui fait quoi

- `spec.rs` : `Want`, la demande d'un champ : sa clé, sa valeur, et ce qu'il fait à la saisie ou à la validation.
  `search` y pose la loupe de recherche à gauche, en petite taille si demandé.
- `store.rs` : `Fields`, qui crée les champs demandés, remet leur valeur quand le cœur la change et oublie les autres.
- `entry.rs` : `entry`, le champ de texte ou sa valeur figée.
