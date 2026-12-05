# dot

La pastille de statut posée dans le coin d'un avatar.

## Qui fait quoi

- `metrics.rs` : `dot_metrics` (largeur, anneau et retrait par taille
  d'avatar) et `dot_frame`, la place de la pastille.
- `colors.rs` : `dot_color`, la couleur relevée sur le web de chaque encre,
  pour un thème sombre ou clair.
- `shape.rs` : `dot_shape`, les rectangles arrondis de chaque présence, et
  `DotInk`, l'encre que chaque fenêtre remplace par sa couleur.
- `tests.rs` : les mesures et la place.
