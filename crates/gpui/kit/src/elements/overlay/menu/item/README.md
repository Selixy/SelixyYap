# item

`MenuItem` : libellé (avec une partie en gras, `strong`, comme le « @nom » de « Rendre muet @nom »), sous-libellé, raccourci (`shortcut`, en gris à droite), icône ou élément (`leading`) avant le libellé, danger, désactivée, case (`checked`), choix courant (`current`, une coche en fin de ligne), bouton radio (`radio`), sous-menu (`children`, ou `submenu` que `on_hover` ouvre). Un clic sur une entrée simple ferme aussi le menu ; une case, un bouton radio ou un sous-menu le laisse ouvert, sauf un sous-menu dont l'entrée a sa propre action (`on_click`) : comme « Paramètres du serveur » du client web, l'action part et le menu se ferme.

## Qui fait quoi

- `build/entry.rs` : l'entrée et son contenu (libellé, sous-libellé, raccourci, icône, élément de tête).
- `build/look.rs` : son allure : danger, désactivée, partie en gras, case, sous-menu.
- `events.rs` : le clic, le survol, et si un clic laisse le menu ouvert.
- `marks/` : les marques de fin de ligne (coche courante, case carrée à coche blanche, chevron, radio), dessinées comme celles de Discord et leurs réglages (`current`, `radio`, `children`).
- `view.rs` : le dessin.
