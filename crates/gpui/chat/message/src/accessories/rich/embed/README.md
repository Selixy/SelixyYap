# embed

## Qui fait quoi

- `frame.rs` : le cadre et sa barre de couleur, la vignette, les grandes images, le pied.
- `head.rs` : site, auteur, titre (lien) et description.
- `fields.rs` : les champs, jusqu'à trois par rangée quand ils sont en ligne.

## Comment

Le cadre se pose dans une colonne alignée au début (`items_start`) : il prend la largeur de son
contenu, bornée à 520, et sa hauteur se calcule à cette largeur. Dans une rangée flex, la hauteur
était mesurée avec la description sur une seule ligne, si bien que le cadre s'arrêtait avant le bas
de l'image ou du texte et que le message suivant se dessinait par-dessus. Les cartes
(`card/frame.rs`) suivent le même placement.
