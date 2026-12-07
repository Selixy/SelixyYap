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

Le fond et les traits suivent `.embedFull_XyW1ZT` : trait de 1 px `--border-subtle`, barre de 4 px
de la couleur de l'aperçu, ou `--border-normal` sans couleur. GPUI n'a qu'une couleur de trait par
élément : la barre est la bordure gauche du cadre, les trois autres traits un calque posé dessus.

Le pied suit `.embedFooterText_XyW1ZT` (`body-xs/medium`) : 12 px sur une ligne de 16, graisse
moyenne.
