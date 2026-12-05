# handlers

## Qui fait quoi

- `movement.rs` : déplacer le curseur, effacer, tout sélectionner.
- `command.rs` : valider, passer à la ligne, abandonner. Échap et les flèches verticales d'une seule ligne remontent aussi au parent.
- `clipboard.rs` : copier, couper, coller. Sans texte à coller, l'action remonte au parent.
