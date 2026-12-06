# scale

Le curseur à repères du client web : une barre de 4 px, un bouton blanc de 16 px et des libellés au-dessus.

## Qui fait quoi

- `mod.rs` : réexporte `scale` et `Mark`.
- `control.rs` : `scale`, qui pose la barre, le remplissage, le bouton et les marques, et les fonctions qui convertissent une part de l'échelle en position.
- `label.rs` : le libellé d'une marque, centré sur sa position, aligné à gauche ou à droite pour les extrémités.
- `mark.rs` : `Mark` (libellé, position, marque courante, graduation) et `Anchor`.

## Comment

La position d'une valeur est une part de 0 à 1 de l'échelle : le bouton est à `SCALE_INSET` du bord, comme sur le client web. Le curseur est en lecture seule sur cette page.

## Pourquoi

Le client web place ses marques à la valeur exacte ; les positions suivent ses mesures.
