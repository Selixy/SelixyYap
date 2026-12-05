# frame

## Qui fait quoi

- `sheet.rs` : `Sheet`, la couche plein écran des réglages d'un serveur (navigation à gauche, page de largeur réglable, rond de fermeture « ESC » à droite de la page) avec, au choix, une barre du bas (`view_with_bar`) ; `view_filled` remplit la hauteur sans défilement global, la page gère ses propres défilements.
- `nav.rs` : les titres, le séparateur et la page de navigation (`nav_page`, ou `nav_page_with` pour y ajouter une icône) ; la ligne est un `NavItem` du kit.
- `menu/` : la liste déroulante.
