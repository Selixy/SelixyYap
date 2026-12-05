# list_row

`ListRow` : la ligne haute d'une liste de personnes. Avant (`leading`), nom (`label`), texte en dessous (`sublabel`), actions rondes à droite (`action`), filet séparé au-dessus (décalé de 16 px, le survol ne le couvre pas, couleur `border_subtle`), fond arrondi au survol, clic (`on_click`).

## Qui fait quoi

- `builder.rs` : la ligne et son contenu.
- `view.rs` : le dessin.

## Pourquoi

Copie du client web de Discord : les lignes de la page Amis (61 px, filet, deux boutons ronds).
