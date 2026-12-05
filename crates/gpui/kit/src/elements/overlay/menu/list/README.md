# list

`Menu` : les entrées (`item`), les séparateurs (`separator`) et les titres de groupe (`group`). Un clic au-dehors appelle `on_dismiss`. Il se place avec un `Popout` nu.

## Qui fait quoi

- `builder.rs` : le menu et ses entrées.
- `view.rs` : le dessin et la fermeture.

## Mesures

Largeur de 144 à 320 px (188 px au moins pour un sous-menu), bord de 8 px autour des entrées, séparateurs à 8 px de marge. Le sous-menu s'ouvre à 4 px du bord de l'entrée qui le porte, aligné sur le haut de cette entrée.
