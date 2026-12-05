# item

`MenuItem` : libellé, sous-libellé, raccourci (`shortcut`, en gris à droite), icône ou élément (`leading`) avant le libellé, danger, désactivée, case (`checked`), choix courant (`current`, une coche en fin de ligne), bouton radio (`radio`), sous-menu (`children`, ou `submenu` que `on_hover` ouvre). Un clic sur une entrée simple ferme aussi le menu ; une case, un bouton radio ou un sous-menu le laisse ouvert.

## Qui fait quoi

- `builder.rs` : l'entrée et son contenu.
- `states.rs` : la case, le sous-menu et les évènements.
- `marks/` : les marques de fin de ligne (coche courante, case carrée à coche blanche, chevron, radio), dessinées comme celles de Discord et leurs réglages (`current`, `radio`, `children`).
- `view.rs` : le dessin.
