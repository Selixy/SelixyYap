# view

## Qui fait quoi

- `state.rs` : `Sidebar`, sa création et la mise à jour de ses lignes.
- `actions.rs` : le menu du clic droit.
- `fold.rs` : les catégories repliées, et ce que le menu d'une catégorie replie (`Folding`).
- `render.rs` : le panneau, avec sa liste virtualisée. Sous l'en-tête d'un serveur, 12 px avant la première ligne (l'espace du client web), et la liste décalée d'un pixel à gauche : chez Discord les lignes d'un serveur partent du bord du panneau, bordure comprise (icône à 88 px), celles de l'accueil non.
